//! Containers put back together from their segments. When the
//! ContainerSegmentRefEntry segments of one entry list hold the whole of
//! a container of fixed size, the container is compiled, and each of its
//! fields is placed in the segment that holds its bits: whole, or, for a
//! field split between segments, as the segments of a value, assembled
//! as a parameter's segments are. Segments that hold only part of their
//! container stay fields of their own, holding their bits as they are.

use std::collections::{HashMap, HashSet};

use super::containers::{SegRef, Segs};
use super::layout::{fixed_bits, static_end};
use super::types::IntValue;
use super::Compiler;
use crate::dump::{Mut, Shared};
use crate::model::{
    copy_parts, invalid, unsupported, Count, Encoding, Item, Key, Local, Pad,
    Result, Segment, Term, Value,
};

/// The items planned for the segments of a container that an entry list
/// holds the whole of.
pub(crate) struct Planned {
    /// The items in place of each of its segments, in packet order.
    pieces: Vec<Vec<Item>>,
    /// How many of them have been placed so far.
    placed: usize,
    /// How many values had been read when its first segment came, once
    /// it has: the IncludeCondition its segments share must read none
    /// read since, so that it holds for all of them or none.
    from: Option<usize>,
}

/// A container segment entry's IncludeCondition, for telling whether the
/// segments of a container share one: `None` without one, or the
/// condition written as XML (`None` again if it can't be written, which
/// matches no other).
pub type SegCond = Option<Option<String>>;

/// Which of a container's segments holds fewer bits than its sizeInBits,
/// when they add up to more than the container (ambiguous 20), as
/// `--resolve-open container-segment-bits` says.
#[derive(Clone, Copy)]
enum Short {
    /// The first, in the order of the segments' `order` attributes, or
    /// else in packet order: the segments are counted back from the
    /// container's end (`last-bits`).
    First,
    /// The last: the segments are laid from the container's start
    /// (`first-bits`), as they are when they add up to exactly it.
    Last,
}

/// One segment of a container in an entry list.
struct Piece {
    /// Its bits, its entry's sizeInBits.
    bits: i64,
    /// Where it is among the container's segments: its order attribute
    /// and which repeat of its entry it is, from 0, ranked as
    /// `--resolve-open segment-repeat-order` says; `None` without an order
    /// attribute.
    rank: Option<(i64, i64)>,
}

/// A field of a container assembled from its segments.
struct Field {
    /// Where it starts, in bits from the container's start.
    at: i64,
    /// The bits it takes.
    bits: i64,
    /// Its item: a Value, a Pad or a Fixed.
    item: Item,
}

/// What compiles the container a segment entry is a segment of, as the
/// entry list's kind includes containers: its items, starting with the
/// Mark at its start. Its arguments are the compiler, the entry and the
/// values read so far, which grow.
pub(crate) type IncludeFn<'f, 'a> = dyn FnMut(
        &mut Compiler<'a>,
        SegRef<'a>,
        &mut Vec<Shared<Local>>,
    ) -> Result<Vec<Item>>
    + 'f;

/// Describes an item a container assembled from its segments can't hold,
/// for a refusal.
///
/// # Arguments
///
/// * `it`   - The item.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// What it is, in words a reader of the XTCE document knows.
fn unplaceable(it: &Item, recs: &crate::model::Records) -> String {
    match it {
        Item::Value(v) => {
            let l = v.local.get(recs);
            if l.optional {
                format!("parameter {}, which is there only sometimes", l.name)
            } else {
                format!("parameter {}, whose size varies", l.name)
            }
        }
        Item::Segment(g) => format!(
            "parameter {} split into segments of its own",
            g.get(recs).local.get(recs).name
        ),
        Item::Seek(_) | Item::EndSeek(_) | Item::NextSeek(_) => {
            "an entry placed with LocationInContainerInBits".into()
        }
        Item::TailSeek(_) | Item::TailPad(_) => {
            "an entry placed from the end of the container".into()
        }
        Item::Cond(_) => {
            "an entry with an IncludeCondition, or the containers derived \
             from an abstract one"
                .into()
        }
        Item::Verify(_) | Item::Mark(_) => "ErrorDetectCorrect checks".into(),
        Item::Transform(_) => "transform algorithms".into(),
        Item::Fill(_) => "a SizeInBits whose size varies".into(),
        Item::Fixed(_) => "a FixedValueEntry repeated as a value says".into(),
        Item::Pad(_) | Item::Require(_) => "padding".into(),
    }
}

impl<'a> Compiler<'a> {
    /// Plans how the containers whose ContainerSegmentRefEntry segments
    /// an entry list holds are put back together. A container of fixed
    /// size whose segments here add up to exactly its size is assembled
    /// from them: its segments hold its bits in the order their `order`
    /// attributes give (all or none of them must have one), or else in
    /// the order they come, the first from its start, as the schema's
    /// annotation of ContainerSegmentRefEntryType says ("the first part of
    /// a container is first", XTCE 1.3 schema, line 508). Then both readings
    /// of ambiguous 20, the segments laid from the container's start or counted
    /// back from its end, agree. Segments that add up to more than the
    /// container, though less than two copies of it, are assembled as
    /// `--resolve-open container-segment-bits` says: under `first-bits` the
    /// last segment, and under `last-bits` the first, holds fewer bits than its
    /// sizeInBits, and takes only those bits of the packet. Segments that add
    /// up to less than their container are fields of their own, as the rest of
    /// it is elsewhere. Segments that all have the same IncludeCondition put
    /// the container back together under it, there when it holds.
    ///
    /// # Arguments
    ///
    /// * `entries` - The entry list's ContainerSegmentRefEntry entries, in
    ///               order, each with its IncludeCondition, if any.
    /// * `path`    - The key of the SpaceSystem the entry list is in.
    /// * `scope`   - The values read before the entry list.
    /// * `where_`  - What the entry list is in, for error messages.
    /// * `segs`    - The entry list's segments; gains the plans.
    /// * `include` - Compiles the container a segment entry is of.
    ///
    /// # Errors
    ///
    /// Unsupported, for segments of a container whose size varies, that
    /// are repeated as a value says, or that add up to at least their
    /// container but can't be put together into it: with IncludeConditions
    /// that aren't all the same, more bits than the container under
    /// `container-segment-bits:reject` (ambiguous 20), or more than the
    /// segment left short has, or a container with an entry a segment
    /// can't hold; Invalid, for
    /// orders missing or given twice; as `include` does.
    pub(crate) fn plan_container_segments(
        &mut self,
        entries: &[(SegRef<'a>, SegCond)],
        path: &Key,
        scope: &[Shared<Local>],
        where_: &str,
        segs: &mut Segs,
        include: &mut IncludeFn<'_, 'a>,
    ) -> Result<()> {
        // The containers, in the order first seen, with their entries.
        let mut groups: Vec<(String, Vec<(SegRef<'a>, SegCond)>)> = Vec::new();
        for (e, cond) in entries {
            let r = self.segment_ref(*e, path)?;
            match groups.iter_mut().find(|g| g.0 == r) {
                Some(g) => g.1.push((*e, cond.clone())),
                None => groups.push((r, vec![(*e, cond.clone())])),
            }
        }
        for (r, group) in groups {
            if let Some(p) =
                self.plan_container(&r, &group, path, scope, where_, include)?
            {
                segs.planned.insert(r, p);
            }
        }
        Ok(())
    }

    /// Plans how one container is put back together from its segments in
    /// an entry list, as [`Compiler::plan_container_segments`] says.
    ///
    /// # Arguments
    ///
    /// * `r`       - The container's qualified name.
    /// * `group`   - Its segment entries, in order, each with its
    ///               IncludeCondition, if any.
    /// * `path`    - The key of the SpaceSystem the entry list is in.
    /// * `scope`   - The values read before the entry list.
    /// * `where_`  - What the entry list is in, for error messages.
    /// * `include` - Compiles the container.
    ///
    /// # Returns
    ///
    /// The plan, or `None` when the segments hold only part of it.
    ///
    /// # Errors
    ///
    /// As [`Compiler::plan_container_segments`].
    fn plan_container(
        &mut self,
        r: &str,
        group: &[(SegRef<'a>, SegCond)],
        path: &Key,
        scope: &[Shared<Local>],
        where_: &str,
        include: &mut IncludeFn<'_, 'a>,
    ) -> Result<Option<Planned>> {
        let same = self.resolve.is("segment-repeat-order", "same");
        let mut pieces: Vec<Piece> = Vec::new();
        let mut varies = false;
        // Whether the segments' IncludeConditions differ: some have one
        // and others don't, or two aren't written alike.
        let differ = group
            .iter()
            .any(|(_, c)| c != &group[0].1 || matches!(c, Some(None)));
        // An entry with an order repeated more than once.
        let mut repeated_order: Option<(i64, i64)> = None;
        for (e, _) in group {
            let bits = e.size_in_bits();
            let Some(rp) = e.repeat() else {
                pieces.push(Piece {
                    bits,
                    rank: e.order().map(|o| (o, 0)),
                });
                continue;
            };
            match self.repeat_values(rp, path, where_)? {
                (IntValue::Int(n), IntValue::Int(_)) => {
                    if let (Some(o), true) = (e.order(), n > 1) {
                        repeated_order.get_or_insert((o, n));
                    }
                    for i in 0..n {
                        pieces.push(Piece {
                            bits,
                            rank: e.order().map(|o| {
                                if same {
                                    (o, i)
                                } else {
                                    (o + i, 0)
                                }
                            }),
                        });
                    }
                }
                _ => varies = true,
            }
        }
        let first = group[0].0;
        // Compiling it leaves nothing behind when it isn't assembled.
        let (checks, fills, issues) = (
            self.included_checks.len(),
            self.tail_fills.len(),
            self.invalid.len(),
        );
        let mut inner = scope.to_vec();
        let items = include(self, first, &mut inner)?;
        let start = match items.first() {
            Some(Item::Mark(m)) => m.id,
            _ => -1,
        };
        let Some((pos, extent)) = static_end(&items, start, &self.recs) else {
            return unsupported(format!(
                "{where_}: segments of container {r}, whose size is known \
                 only when it is decoded; tcs-xtce puts a container back \
                 together from its segments only when its size is fixed, \
                 as only then can it tell which of the container's bits \
                 each segment holds. Give {r} entries of fixed size, or a \
                 BinaryEncoding with a fixed SizeInBits"
            ));
        };
        let size = pos.max(extent);
        if varies {
            return unsupported(format!(
                "{where_}: segments of container {r} repeated as many times \
                 as a value says, so that tcs-xtce can't tell whether they \
                 make up the whole container, which it then puts back \
                 together; give the RepeatEntry a FixedValue Count"
            ));
        }
        let got: i64 = pieces.iter().map(|p| p.bits).sum();
        // A segment bigger than the whole container is an issue
        // `check_container_segments` reports.
        if got < size || pieces.iter().any(|p| p.bits > size) {
            // Only part of it: the rest is elsewhere, and its segments are
            // fields of their own.
            self.included_checks.truncate(checks);
            self.tail_fills.truncate(fills);
            self.invalid.truncate(issues);
            return Ok(None);
        }
        let assembled = |why: &str| -> Result<Option<Planned>> {
            unsupported(format!(
                "{where_}: the segments of container {r} have {got} bits, \
                 enough for the whole {size}-bit container, which tcs-xtce \
                 then puts back together, but {why}"
            ))
        };
        if differ {
            return assembled(
                "their IncludeConditions aren't all the same (some have \
                 none, or two are written differently), and tcs-xtce \
                 doesn't yet put together a container that may be only \
                 partly there; give every segment the same \
                 IncludeCondition, or none and put one on an entry that \
                 includes the whole container",
            );
        }
        if got >= 2 * size {
            return assembled(&format!(
                "that is more than one copy of it, and tcs-xtce puts \
                 together only one copy of a container from the segments \
                 of one entry list; give its segments sizeInBits that add \
                 up to {size}"
            ));
        }
        let short = match self.resolve.get("container-segment-bits") {
            _ if got == size => Short::Last,
            "first-bits" => Short::Last,
            "last-bits" => Short::First,
            _ => {
                return crate::resolve::rejected(
                    "container-segment-bits",
                    where_,
                    &format!(
                        "the segments of container {r} have {got} bits, \
                         more than its {size}, so one segment holds fewer \
                         bits than its sizeInBits, and XTCE doesn't say \
                         which one: the last, counting from the \
                         container's start, or the first, counting back \
                         from its end (ambiguous 20); give its segments \
                         sizeInBits that add up to {size}"
                    ),
                )
            }
        };
        if let Some((o, n)) = repeated_order {
            if self.resolve.is("segment-repeat-order", "reject") {
                return crate::resolve::rejected(
                    "segment-repeat-order",
                    where_,
                    &format!(
                        "a segment entry of container {r} with \
                         order=\"{o}\" is repeated {n} times, and XTCE \
                         doesn't say which parts of the container the \
                         repeats are (undefined 87): give each segment an \
                         entry and an order of its own"
                    ),
                );
            }
        }
        let ranges = segment_ranges(&pieces, got - size, short, r, where_)?;
        let (fields, late) = self.segment_fields(&items, r, where_)?;
        let mut pieces = self.place_fields(&fields, &ranges, r, where_)?;
        // Its RestrictionCriteria are checked once all of it is read.
        pieces.last_mut().expect("a segment").extend(late);
        Ok(Some(Planned {
            pieces,
            placed: 0,
            from: None,
        }))
    }

    /// Lays out the fields of a container to be assembled from its
    /// segments, from its compiled items.
    ///
    /// # Arguments
    ///
    /// * `items`  - The container's items, starting with the Mark at its
    ///              start.
    /// * `r`      - The container's qualified name, for error messages.
    /// * `where_` - What holds its segments, for error messages.
    ///
    /// # Returns
    ///
    /// Its fields, in order, and the RestrictionCriteria of the containers
    /// it extends, to check once all of it is read.
    ///
    /// # Errors
    ///
    /// Unsupported, for an item other than a parameter of fixed size that
    /// is always there, a FixedValueEntry of fixed size, padding, or
    /// RestrictionCriteria.
    fn segment_fields(
        &self,
        items: &[Item],
        r: &str,
        where_: &str,
    ) -> Result<(Vec<Field>, Vec<Item>)> {
        let mut fields = Vec::new();
        let mut late = Vec::new();
        let mut at = 0;
        let start = match items.first() {
            Some(Item::Mark(m)) => Some(m.id),
            _ => None,
        };
        let refuse = |what: String| -> Result<(Vec<Field>, Vec<Item>)> {
            unsupported(format!(
                "{where_}: container {r}, whose segments make it up here, \
                 holds {what}; tcs-xtce puts a container back together from \
                 its segments only when it holds parameters of fixed size \
                 that are always there, FixedValueEntry entries and \
                 padding, one after another, and the RestrictionCriteria \
                 of the containers it extends"
            ))
        };
        for (i, it) in items.iter().enumerate() {
            let bits = match it {
                Item::Mark(_) if i == 0 => continue,
                Item::Require(_) => {
                    late.push(it.clone());
                    continue;
                }
                Item::Value(v) => {
                    let l = v.local.get(&self.recs);
                    match fixed_bits(l.vt()) {
                        Some(b) if !l.optional && v.assembled == 0 => b,
                        _ => return refuse(unplaceable(it, &self.recs)),
                    }
                }
                Item::Pad(p) => p.bits,
                Item::Fixed(f) if !f.varies() => f.max_bits(),
                // Padding to the container's fixed SizeInBits.
                Item::Fill(f) if Some(f.start) == start => {
                    let Count::Int(size) = f.size else {
                        return refuse(unplaceable(it, &self.recs));
                    };
                    let bits = size - at;
                    if bits > 0 {
                        fields.push(Field {
                            at,
                            bits,
                            item: Item::Pad(Pad { bits }),
                        });
                        at += bits;
                    }
                    continue;
                }
                _ => return refuse(unplaceable(it, &self.recs)),
            };
            fields.push(Field {
                at,
                bits,
                item: it.clone(),
            });
            at += bits;
        }
        Ok((fields, late))
    }

    /// Places a container's fields in the segments that hold their bits.
    ///
    /// # Arguments
    ///
    /// * `fields` - The container's fields, in order.
    /// * `ranges` - The bits of the container each segment holds, from
    ///              its start: first and past the last, in packet order.
    /// * `r`      - The container's qualified name, for error messages.
    /// * `where_` - What holds its segments, for error messages.
    ///
    /// # Returns
    ///
    /// The items in place of each segment, in packet order.
    ///
    /// # Errors
    ///
    /// Unsupported, for a field split between segments that is a
    /// FixedValueEntry, a repeated container, binary data that isn't
    /// whole bytes, or more than 64 bits.
    fn place_fields(
        &mut self,
        fields: &[Field],
        ranges: &[(i64, i64)],
        r: &str,
        where_: &str,
    ) -> Result<Vec<Vec<Item>>> {
        let mut out: Vec<Vec<Item>> = vec![Vec::new(); ranges.len()];
        for f in fields {
            let end = f.at + f.bits;
            // The segments holding its bits, in packet order: never one
            // cut to no bits, which holds none of the container.
            let holding: Vec<usize> = (0..ranges.len())
                .filter(|&s| {
                    let (a, b) = ranges[s];
                    a < b
                        && ((a < end && b > f.at) || (f.bits == 0 && a == f.at))
                })
                .collect();
            if let [s] = holding[..] {
                out[s].push(f.item.clone());
                continue;
            }
            let Some(&last) = holding.last() else {
                // Nothing holds a field of no bits at the container's
                // end: the segment that ends there does, the first in
                // packet order that holds any bits.
                let s = (0..ranges.len())
                    .find(|&s| ranges[s].1 == f.at && ranges[s].0 < f.at)
                    .expect("a segment at the container's end");
                out[s].push(f.item.clone());
                continue;
            };
            let overlap = |s: usize| {
                let (a, b) = ranges[s];
                (a.max(f.at), b.min(end))
            };
            match &f.item {
                Item::Pad(_) => {
                    for &s in &holding {
                        let (a, b) = overlap(s);
                        out[s].push(Item::Pad(Pad { bits: b - a }));
                    }
                }
                Item::Value(v) => {
                    let local = v.local;
                    self.split_field(local, f.bits, r, where_)?;
                    for &s in &holding {
                        let (_, b) = overlap(s);
                        let (a, _) = overlap(s);
                        let seg = Mut::new(
                            &mut self.recs,
                            Segment {
                                local,
                                bits: b - a,
                                total: f.bits,
                                shift: end - b,
                                first: s == holding[0],
                            },
                        );
                        out[s].push(Item::Segment(seg));
                    }
                    out[last].push(Item::Value(Value {
                        local,
                        assembled: f.bits,
                    }));
                    self.segmented.insert(local.get(&self.recs).id);
                }
                _ => {
                    return unsupported(format!(
                        "{where_}: a FixedValueEntry of container {r} lies \
                         across two of its segments; tcs-xtce puts a \
                         container back together only when each of its \
                         FixedValueEntry entries lies within one segment: \
                         give the segments sizes whose edges fall between \
                         entries"
                    ))
                }
            }
        }
        Ok(out)
    }

    /// Checks that a parameter of a container can be split between the
    /// container's segments and assembled from them, as a parameter's own
    /// segments are.
    ///
    /// # Arguments
    ///
    /// * `local`  - The parameter's Local.
    /// * `bits`   - The bits it takes in the container.
    /// * `r`      - The container's qualified name, for error messages.
    /// * `where_` - What holds its segments, for error messages.
    ///
    /// # Errors
    ///
    /// Unsupported, if it is a repeated container, binary data that takes
    /// more bits than it holds, or more than 64 bits.
    fn split_field(
        &self,
        local: Shared<Local>,
        bits: i64,
        r: &str,
        where_: &str,
    ) -> Result<()> {
        let l = local.get(&self.recs);
        let vt = l.vt();
        let padded = matches!(&vt.enc, Encoding::Binary(b) if b.bits != bits);
        if bits <= 64 && !padded && copy_parts(vt).is_none() {
            return Ok(());
        }
        unsupported(format!(
            "{where_}: parameter {} of container {r}, {bits} bits, lies \
             across two of the container's segments; tcs-xtce assembles a \
             parameter split between segments only when it is at most 64 \
             bits, and not a repeated container or binary data padded to \
             whole bytes: give the segments sizes whose edges fall between \
             such parameters",
            l.name
        ))
    }

    /// Gives the items in place of a ContainerSegmentRefEntry whose
    /// container [`Compiler::plan_container_segments`] planned to put back
    /// together: those of its next segments, one for each repeat.
    ///
    /// # Arguments
    ///
    /// * `e`      - The entry.
    /// * `path`   - The key of the SpaceSystem it is in.
    /// * `where_` - What it is in, for error messages.
    /// * `segs`   - The entry list's segments, with the plans.
    /// * `scope`  - The values read so far; grows by the parameters the
    ///              items complete.
    /// * `cond`   - Its IncludeCondition, compiled, if it has one: the
    ///              same as every other segment's of the container.
    ///
    /// # Returns
    ///
    /// The items, or `None` when its container isn't put back together.
    ///
    /// # Errors
    ///
    /// Unsupported, if its RepeatEntry's Count is out of range, or its
    /// IncludeCondition reads a value read since the container's first
    /// segment.
    pub(crate) fn planned_segment(
        &mut self,
        e: SegRef<'_>,
        path: &Key,
        where_: &str,
        segs: &mut Segs,
        scope: &mut Vec<Shared<Local>>,
        cond: Option<&[Term]>,
    ) -> Result<Option<Vec<Item>>> {
        if e.parameter_ref().is_some() {
            return Ok(None);
        }
        let r = self.segment_ref(e, path)?;
        if !segs.planned.contains_key(&r) {
            return Ok(None);
        }
        let (n, gap) = match e.repeat() {
            None => (1, 0),
            Some(rp) => match self.repeat_values(rp, path, where_)? {
                (IntValue::Int(n), IntValue::Int(g)) => (n.max(0) as usize, g),
                _ => unreachable!("planned only for a fixed count"),
            },
        };
        let p = segs.planned.get_mut(&r).expect("planned");
        // The condition the segments share holds for all of them or none
        // only if it reads nothing read since the first of them.
        let from = *p.from.get_or_insert(scope.len());
        let since = &scope[from.min(scope.len())..];
        let late = cond
            .into_iter()
            .flatten()
            .flat_map(|t| t.locals(&self.recs))
            .find(|l| since.iter().any(|s| s.same(l)));
        if let Some(l) = late {
            return unsupported(format!(
                "{where_}: the segments of container {r} share an \
                 IncludeCondition that reads {}, which is read after the \
                 first of them, so that the condition may hold for some \
                 of the segments and not for others; tcs-xtce doesn't \
                 yet put together a container whose segments' condition \
                 may change between them: make the condition read only \
                 values that come before the first segment",
                l.get(&self.recs).name
            ));
        }
        let mut out = Vec::new();
        for (i, got) in p.pieces[p.placed..p.placed + n].iter().enumerate() {
            // The Offset between repeats, which aren't the container's
            // bits.
            if i > 0 && gap > 0 {
                out.push(Item::Pad(Pad { bits: gap }));
            }
            for it in got {
                if let Item::Value(v) = it {
                    scope.push(v.local);
                }
            }
            out.extend(got.iter().cloned());
        }
        p.placed += n;
        Ok(Some(out))
    }
}

/// Gives the bits of a container that each of its segments holds, when
/// the segments add up to at least its size: in the order their `order`
/// attributes give, or else in the order they come, one after another
/// from the container's start. Where they add up to more than it, one
/// segment, the first or the last in that order, holds that many bits
/// fewer than its sizeInBits, down to none, and takes only the bits it
/// holds of the packet: the user's decision, from 660.1-G-2 4.3.4.8.6,
/// which has a segment's size reduced from the end of the container.
///
/// # Arguments
///
/// * `pieces` - The segments, in packet order.
/// * `excess` - The bits by which they add up to more than the container.
/// * `short`  - Which of them holds fewer bits, if `excess` isn't 0.
/// * `r`      - The container's qualified name, for error messages.
/// * `where_` - What holds them, for error messages.
///
/// # Returns
///
/// The first bit of each and the bit past its last, from the container's
/// start, in packet order.
///
/// # Errors
///
/// Invalid, if some have an order and others don't, or two have the same;
/// Unsupported, if the excess is more than the bits of the segment left
/// short, so that another one would be short too. Cut to no bits, the
/// segment holds none of the container and takes no bits of the packet.
fn segment_ranges(
    pieces: &[Piece],
    excess: i64,
    short: Short,
    r: &str,
    where_: &str,
) -> Result<Vec<(i64, i64)>> {
    let mut order: Vec<usize> = (0..pieces.len()).collect();
    if pieces.iter().any(|p| p.rank.is_some()) {
        let mut seen = HashSet::new();
        if pieces
            .iter()
            .any(|p| p.rank.is_none() || !seen.insert(p.rank))
        {
            return invalid(format!(
                "{where_}: segments of container {r} whose order is missing \
                 or repeated"
            ));
        }
        order.sort_by_key(|&i| pieces[i].rank);
    }
    let cut = match short {
        Short::First => order[0],
        Short::Last => order[order.len() - 1],
    };
    // The short segment may be cut to no bits, holding none of the
    // container (the user's decision, 2026-12-28), but no further.
    if pieces[cut].bits < excess {
        let which = match short {
            Short::First => "first",
            Short::Last => "last",
        };
        return unsupported(format!(
            "{where_}: the segments of container {r} have {excess} bits \
             more than it, more than its {which} segment has, {}, so that \
             cutting that segment to no bits still leaves them too many, \
             and another segment would hold fewer bits than its \
             sizeInBits too; tcs-xtce reads segments that add up to more \
             than their container only when one of them alone is left \
             short, or holds none of it: give its segments sizeInBits \
             that add up to the container's size",
            pieces[cut].bits
        ));
    }
    let mut ranges: HashMap<usize, (i64, i64)> = HashMap::new();
    let mut at = 0;
    for i in order {
        let bits = pieces[i].bits - if i == cut { excess } else { 0 };
        ranges.insert(i, (at, at + bits));
        at += bits;
    }
    Ok((0..pieces.len()).map(|i| ranges[&i]).collect())
}
