//! Where items are and how many bits they take, as the Python parser's
//! `fixed_bits`, `static_end`, `max_bits` and their kin measure them.

use std::collections::HashMap;

use super::types::item_bits;
use crate::model::Records;
use crate::model::{
    copy_parts, invalid, unsupported, Choice, Count, DynSize, Encoding, Fit,
    Item, Order, Result, Span, Term, VType,
};

/// Finds the bits a value of a type always occupies.
///
/// # Arguments
///
/// * `vt` - The type.
///
/// # Returns
///
/// The bits, or `None` if it varies.
pub(crate) fn fixed_bits(vt: &VType) -> Option<i64> {
    match &vt.enc {
        Encoding::Array(e) => {
            let b = fixed_bits(&e.elem)?;
            let Count::Int(n) = e.count else {
                return None;
            };
            if matches!(e.gap, Count::Dyn(_)) && n > 1 {
                return None;
            }
            Some(n * b + (n - 1).max(0) * e.gap.max_total())
        }
        Encoding::Aggregate(e) if e.body.is_some() => {
            e.body.as_ref().and_then(|b| b.bits)
        }
        Encoding::Aggregate(e) => {
            let mut sum = 0;
            for m in &e.members {
                sum += fixed_bits(&m.vtype)?;
            }
            Some(sum)
        }
        Encoding::String(e) => {
            if e.dyn_.is_none() {
                e.fixed_bits
            } else {
                None
            }
        }
        Encoding::Binary(e) => {
            if e.dyn_.is_some() {
                None
            } else {
                Some(e.span())
            }
        }
        e => Some(e.bits()),
    }
}

/// Gives the bits an item takes itself, for those whose size the Python
/// reads as `it.bits`.
///
/// # Arguments
///
/// * `it`   - The item.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// Its bits: a Pad's, a Fixed's or a TailPad's (the most it may take), a
/// Segment's, a Transform's, a TailSeek's 7, and 0 for those that take
/// none.
pub fn own_bits(it: &Item, recs: &Records) -> i64 {
    match it {
        Item::Pad(p) => p.bits,
        Item::Fixed(f) => f.max_bits(),
        Item::Segment(s) => s.get(recs).bits,
        Item::TailPad(t) => t.bits.max_total(),
        Item::TailSeek(_) => 7,
        Item::Transform(t) => t.get(recs).bits(),
        Item::Require(_) | Item::Verify(_) | Item::Fill(_) => 0,
        _ => panic!("own_bits of an item with no bits of its own"),
    }
}

/// Finds where a list of items ends, when that doesn't depend on the
/// data.
///
/// # Arguments
///
/// * `items` - The items.
/// * `start` - The id of the Mark they are measured from.
/// * `recs`  - The records of the model.
///
/// # Returns
///
/// (position, furthest bit) after them, in bits from the Mark, or `None`
/// when they depend on the data.
pub(crate) fn static_end(
    items: &[Item],
    start: i64,
    recs: &Records,
) -> Option<(i64, i64)> {
    let (mut pos, mut extent) = (0i64, 0i64);
    let mut marks: HashMap<i64, i64> = HashMap::from([(start, 0)]);
    for it in items {
        match it {
            Item::Cond(_) | Item::TailSeek(_) => return None,
            Item::Fixed(f) if f.varies() => return None,
            Item::Transform(t) if t.get(recs).raw.is_none() => return None,
            Item::Fill(f) => {
                let Count::Int(size) = f.size else {
                    return None;
                };
                let end = marks.get(&f.start)? + size;
                // A size that entries may run past is the least the
                // container takes (size-overrun:entries-win); one that
                // only checks them moves nothing (union-size:
                // declared-size).
                pos = match f.fit {
                    Fit::Exact => end,
                    Fit::Floor => pos.max(end),
                    Fit::Check => pos,
                };
            }
            Item::Seek(s) => {
                if s.varies() {
                    return None;
                }
                let Count::Int(off) = s.offset else {
                    return None;
                };
                pos = match s.from_start {
                    Some(m) => *marks.get(&m)?,
                    None => pos,
                } + off;
            }
            Item::Mark(m) => {
                marks.insert(m.id, pos);
            }
            Item::Value(v) => {
                let bits = if v.assembled != 0 {
                    0
                } else {
                    fixed_bits(&v.local.get(recs).vt().clone())?
                };
                pos += bits;
            }
            other => pos += own_bits(other, recs),
        }
        extent = extent.max(pos);
    }
    Some((pos, extent))
}

/// Gives the criteria of a conditional block and the blocks inside it.
///
/// # Arguments
///
/// * `it` - The item.
///
/// # Returns
///
/// The terms, none for an item that isn't a Cond.
pub(crate) fn conds(it: &Item) -> Vec<Term> {
    let Item::Cond(c) = it else {
        return Vec::new();
    };
    let mut out = c.criteria.clone();
    for i in &c.items {
        out.extend(conds(i));
    }
    out
}

/// Gives the bytes after a value that encoding it may use for a while.
///
/// # Arguments
///
/// * `vt` - The value's type.
///
/// # Returns
///
/// The bytes, for the value and those inside it.
pub(crate) fn work_bytes(vt: &VType) -> i64 {
    if let Encoding::Aggregate(e) = &vt.enc {
        if let Some(b) = &e.body {
            return b.work;
        }
    }
    let inner = match &vt.enc {
        Encoding::Array(e) => work_bytes(&e.elem),
        Encoding::Aggregate(e) => e
            .members
            .iter()
            .map(|m| work_bytes(&m.vtype))
            .max()
            .unwrap_or(0),
        _ => 0,
    };
    match &vt.enc {
        Encoding::Xform(e) if !e.time => e.cap,
        _ => inner,
    }
}

/// Measures a value whose size varies by the values that give it, for a
/// location from an end.
///
/// # Arguments
///
/// * `vt` - The value's type, whose sizes are bound.
///
/// # Returns
///
/// The Span, or `None` for a size that only decoding the value tells.
pub(crate) fn span_of(vt: &VType) -> Option<Span> {
    match &vt.enc {
        Encoding::Array(e) => fixed_bits(&e.elem).map(|each| Span {
            count: e.count.clone(),
            each,
            gap: e.gap.clone(),
            whole: false,
        }),
        // A size in bits, rounded up to whole bytes under
        // binary-span:whole-bytes (incomplete 6).
        Encoding::Binary(e) => e.dyn_.as_ref().map(|d| Span {
            count: Count::Dyn(Box::new(if e.dyn_bits {
                d.in_bits()
            } else {
                d.clone()
            })),
            each: if e.dyn_bits { 1 } else { 8 },
            gap: Count::Int(0),
            whole: e.dyn_bits
                && e.dyn_span == i64::from(tcsxtce::packet::SPAN_WHOLE),
        }),
        Encoding::String(e) => e.dyn_.as_ref().map(|d| Span {
            count: Count::Dyn(Box::new(d.clone())),
            each: 8,
            gap: Count::Int(0),
            whole: false,
        }),
        _ => None,
    }
}

/// A position among items, or a list of alternatives, as `alternatives`
/// groups them.
#[derive(Debug, Clone)]
pub(crate) enum Alt {
    /// One item.
    One(Item),
    /// Alternatives: each a branch of items.
    Branches(Vec<Vec<Alt>>),
}

/// Groups the alternatives among items.
///
/// # Arguments
///
/// * `items` - The items.
///
/// # Returns
///
/// The items as `walk(inner=false)` gives them, but with each run of
/// Conds that are alternatives (the same nonzero group) as one list of
/// branches.
pub(crate) fn alternatives(items: &[Item]) -> Vec<Alt> {
    let mut out: Vec<Alt> = Vec::new();
    let mut group = 0;
    for it in items {
        if let Item::Cond(c) = it {
            if c.group != 0 {
                let branch = alternatives(&c.items);
                if c.group == group {
                    if let Some(Alt::Branches(b)) = out.last_mut() {
                        b.push(branch);
                    }
                } else {
                    out.push(Alt::Branches(vec![branch]));
                }
                group = c.group;
                continue;
            }
        }
        group = 0;
        match it {
            Item::Cond(c) => out.extend(alternatives(&c.items)),
            _ => out.push(Alt::One(it.clone())),
        }
    }
    out
}

/// Bounds the bits a packet occupies.
///
/// # Arguments
///
/// * `items` - Its items.
/// * `recs`  - The records of the model.
///
/// # Returns
///
/// The most bits it may occupy, and encoding may use while transforming
/// data.
pub fn max_bits(items: &[Item], recs: &Records) -> i64 {
    measure(items, 0, recs).1
}

/// Bounds where a list of items ends and the bits it occupies. A Mark
/// that isn't among them nor `start` is taken as where they start, which
/// bounds where a location from a Mark before them places an entry.
///
/// # Arguments
///
/// * `items` - The items.
/// * `start` - The id of the Mark they are measured from.
/// * `recs`  - The records of the model.
///
/// # Returns
///
/// The furthest position after them, and the most bits they may occupy
/// and encoding may use while transforming data, in bits from the Mark.
pub(crate) fn measure(
    items: &[Item],
    start: i64,
    recs: &Records,
) -> (i64, i64) {
    walk_bounds(items, start, recs, true)
}

/// Bounds the furthest bit a list of items reaches: the most bits they
/// may occupy, not counting what encoding uses while transforming data.
///
/// # Arguments
///
/// * `items` - The items.
/// * `start` - The id of the Mark they are measured from.
/// * `recs`  - The records of the model.
///
/// # Returns
///
/// The furthest bit, in bits from the Mark.
pub(crate) fn max_extent(items: &[Item], start: i64, recs: &Records) -> i64 {
    walk_bounds(items, start, recs, false).1
}

/// Bounds where a list of items ends and the furthest bit it reaches, as
/// [`measure`] and [`max_extent`] give them.
///
/// # Arguments
///
/// * `items` - The items.
/// * `start` - The id of the Mark they are measured from.
/// * `recs`  - The records of the model.
/// * `work`  - Whether the bits encoding uses while transforming data
///             count as reached.
///
/// # Returns
///
/// The furthest position after them, and the furthest bit, in bits from
/// the Mark.
fn walk_bounds(
    items: &[Item],
    start: i64,
    recs: &Records,
    work: bool,
) -> (i64, i64) {
    /// Where the walk is.
    struct State {
        /// The position.
        pos: i64,
        /// The furthest bit.
        extent: i64,
        /// Where each Mark is.
        marks: HashMap<i64, i64>,
        /// Whether the bits encoding uses while transforming data count.
        work: bool,
    }
    /// Advances the state over items.
    ///
    /// # Arguments
    ///
    /// * `st`    - The state.
    /// * `items` - The items, as `alternatives` gives them.
    /// * `recs`  - The records of the model.
    fn run(st: &mut State, items: &[Alt], recs: &Records) {
        for a in items {
            let it = match a {
                Alt::Branches(bs) => {
                    let start = st.pos;
                    let mut ends = Vec::new();
                    for b in bs {
                        st.pos = start;
                        run(st, b, recs);
                        ends.push(st.pos);
                    }
                    st.pos = ends.into_iter().max().unwrap_or(start);
                    continue;
                }
                Alt::One(it) => it,
            };
            if let (Item::Transform(t), true) = (it, st.work) {
                let t = t.get(recs);
                st.extent = st.extent.max(st.pos + 8 * (t.cap + t.out_cap));
            }
            match it {
                Item::Seek(s) => {
                    st.pos = match s.from_start {
                        Some(m) => st.marks.get(&m).copied().unwrap_or(0),
                        None => st.pos,
                    } + s.offset.max_total();
                }
                Item::Fill(f) if f.fit.pads() => {
                    let m = st.marks.get(&f.start).copied().unwrap_or(0);
                    st.pos = st.pos.max(m + f.max_size());
                }
                // A check of the size moves nothing (union-size:
                // declared-size).
                Item::Fill(_) => {}
                Item::Mark(m) => {
                    st.marks.insert(m.id, st.pos);
                }
                Item::Value(v) => {
                    let vt = v.local.get(recs).vt().clone();
                    st.pos += if v.assembled != 0 { 0 } else { item_bits(&vt) };
                    if st.work {
                        st.extent = st.extent.max(st.pos + 8 * work_bytes(&vt));
                    }
                }
                other => st.pos += own_bits(other, recs),
            }
            st.extent = st.extent.max(st.pos);
        }
    }
    let mut st = State {
        pos: 0,
        extent: 0,
        marks: HashMap::from([(start, 0)]),
        work,
    };
    run(&mut st, &alternatives(items), recs);
    (st.pos, st.extent)
}

/// Bounds the bytes that encoding saves while it lays an alternative over
/// the others of its group taken before it (`--resolve-open
/// dynamic-match:overlay`): those that hold the bits from where the group
/// starts to where the furthest of them ends.
///
/// # Arguments
///
/// * `items` - The items the group is among.
/// * `group` - The group.
/// * `recs`  - The records of the model.
///
/// # Returns
///
/// The bytes: those of the alternative that may take the most bits, and
/// one more, for a start in the middle of a byte.
pub fn overlay_bytes(items: &[Item], group: i64, recs: &Records) -> i64 {
    let most = items
        .iter()
        .filter_map(|it| match it {
            Item::Cond(c) if c.group == group => {
                Some(measure(&c.items, -1, recs).1)
            }
            _ => None,
        })
        .max()
        .unwrap_or(0);
    (most.max(0) + 7) / 8 + 1
}

/// Bounds the bytes that encoding saves while it lays an alternative over
/// others, for every group of alternatives laid over one another among
/// items, in conditions, transformed data and the copies of repeated
/// containers too.
///
/// # Arguments
///
/// * `items` - The items.
/// * `recs`  - The records of the model.
///
/// # Returns
///
/// The most bytes any group needs; 0 if there is none.
pub(crate) fn most_overlay_bytes(items: &[Item], recs: &Records) -> i64 {
    items
        .iter()
        .map(|it| match it {
            Item::Cond(c) => {
                let own = if c.choice == Choice::Overlay {
                    overlay_bytes(items, c.group, recs)
                } else {
                    0
                };
                own.max(most_overlay_bytes(&c.items, recs))
            }
            Item::Transform(t) => most_overlay_bytes(&t.get(recs).items, recs),
            Item::Value(v) => v
                .local
                .get(recs)
                .vtype
                .as_deref()
                .and_then(copy_parts)
                .map_or(0, |(_, _, b)| most_overlay_bytes(&b.items, recs)),
            _ => 0,
        })
        .max()
        .unwrap_or(0)
}

/// Works out how a repeated container's copy keeps transformed data in
/// it on byte boundaries.
///
/// # Arguments
///
/// * `items`  - The copy's entries.
/// * `start`  - The id of the Mark at its start.
/// * `where_` - What the container is, for error messages.
/// * `recs`   - The records of the model.
///
/// # Returns
///
/// Whether the copy must start on a byte boundary, and where it then
/// ends, in bits after one (`None` if that depends on the data).
///
/// # Errors
///
/// Unsupported, if transformed data in it may not start on a byte
/// boundary even when the copy does.
pub(crate) fn copy_alignment(
    items: &[Item],
    start: i64,
    where_: &str,
    recs: &Records,
) -> Result<(bool, Option<i64>)> {
    let mut marks = HashMap::from([(start, None)]);
    let mut mix = Mix::default();
    let aligned =
        walk_aligned(items, None, &mut marks, where_, recs, &mut mix).is_err();
    let mut marks = HashMap::from([(start, Some(0))]);
    let end = walk_aligned(items, Some(0), &mut marks, where_, recs, &mut mix)?;
    Ok((aligned, end))
}

/// Refuses transformed data that may not start on a byte boundary, as
/// `--resolve-open transform-start:reject` says (undefined 30).
///
/// # Arguments
///
/// * `where_` - What the packet is, for the message.
/// * `name`   - The transformed data's name.
///
/// # Returns
///
/// Never.
///
/// # Errors
///
/// Always Unsupported, naming the issue.
fn misaligned<T>(where_: &str, name: &str) -> Result<T> {
    crate::resolve::rejected(
        "transform-start",
        where_,
        &format!(
            "transformed data {name} may not start on a byte boundary, and \
             XTCE doesn't say how a transform algorithm takes data that \
             doesn't (undefined 30)"
        ),
    )
}

/// Checks that transformed data starts on a byte boundary, as the
/// transform works on whole bytes.
///
/// # Arguments
///
/// * `items`  - A packet's items.
/// * `where_` - What it is, for error messages.
/// * `recs`   - The records of the model.
///
/// # Errors
///
/// Unsupported, if transformed data may not start on a byte boundary.
pub(crate) fn check_aligned(
    items: &[Item],
    where_: &str,
    recs: &Records,
) -> Result<()> {
    let mut marks: HashMap<i64, Option<i64>> = HashMap::from([(0, Some(0))]);
    walk_aligned(
        items,
        Some(0),
        &mut marks,
        where_,
        recs,
        &mut Mix::default(),
    )?;
    Ok(())
}

/// Says whether a packet's items surely end on a byte boundary, so that no
/// padding to its last byte follows them.
///
/// # Arguments
///
/// * `items` - The packet's items.
/// * `recs`  - The records of the model.
///
/// # Returns
///
/// Whether they do; false where that depends on the data.
pub(crate) fn ends_on_byte(items: &[Item], recs: &Records) -> bool {
    let mut marks: HashMap<i64, Option<i64>> = HashMap::from([(0, Some(0))]);
    let mut mix = Mix::default();
    let end = walk_aligned(items, Some(0), &mut marks, "", recs, &mut mix);
    matches!(end, Ok(Some(0)))
}

/// Finds two fields of different `bitOrder` that may share a byte, which
/// XTCE doesn't say may happen, nor how such a byte's bits are numbered
/// (undefined 2).
///
/// # Arguments
///
/// * `items`  - A packet's items.
/// * `where_` - What it is, for error messages.
/// * `recs`   - The records of the model.
///
/// # Returns
///
/// The names of the first two such fields, the earlier first, or `None`
/// if there are none.
///
/// # Errors
///
/// As [`check_aligned`]'s.
pub(crate) fn mixed_bit_order(
    items: &[Item],
    where_: &str,
    recs: &Records,
) -> Result<Option<(String, String)>> {
    let mut marks: HashMap<i64, Option<i64>> = HashMap::from([(0, Some(0))]);
    let mut mix = Mix::default();
    walk_aligned(items, Some(0), &mut marks, where_, recs, &mut mix)?;
    Ok(mix.found)
}

/// Finds a value laid out as `--resolve-open
/// partial-byte-order:lsb-first-fill` reads undefined 3, or as
/// `--match-implementation partial-byte-order:yamcs` copies Yamcs, filling
/// each octet from its least significant bit, that may share an octet with
/// anything else: another field, a fixed value, padding or a gap. Its bits
/// are not where its location puts them in the stream, so either may
/// overwrite the other's. Values laid out so share octets with each other
/// as C bit fields do.
///
/// # Arguments
///
/// * `items`  - A packet's items.
/// * `where_` - What it is, for error messages.
/// * `recs`   - The records of the model.
///
/// # Returns
///
/// The first two such things, the earlier first, each named, bits of no
/// field as "padding, a gap or a fixed value"; or, where none is found,
/// the name of the first such value the packet may have, the second
/// `None`.
///
/// # Errors
///
/// As [`check_aligned`]'s.
pub(crate) fn fill_clash(
    items: &[Item],
    where_: &str,
    recs: &Records,
) -> Result<Option<(String, Option<String>)>> {
    let mut marks: HashMap<i64, Option<i64>> = HashMap::from([(0, Some(0))]);
    let mut mix = Mix {
        fills: true,
        ..Mix::default()
    };
    walk_aligned(items, Some(0), &mut marks, where_, recs, &mut mix)?;
    let named = |n: String| {
        if n.is_empty() {
            "padding, a gap or a fixed value".to_string()
        } else {
            n
        }
    };
    if let Some((a, b)) = mix.clash {
        return Ok(Some((named(a), Some(named(b)))));
    }
    Ok(mix.filled.map(|n| (n, None)))
}

/// Where [`Mix::open`] keeps a value that fills octets from their least
/// significant bit.
const FILL: usize = 2;

/// Where [`Mix::open`] keeps bits with no bit order: padding, a gap or a
/// fixed value.
const NO_ORDER: usize = 3;

/// What a walk of a packet's items finds of fields of different
/// `bitOrder` in one byte (undefined 2), and, where asked, of values
/// filling octets from their least significant bit that share one with
/// anything else.
#[derive(Debug, Clone, Default)]
struct Mix {
    /// What may hold bits of the byte the walk is in, none at a byte
    /// boundary: a field most significant bit first, a field least
    /// significant bit first, a value filling octets from the least
    /// significant bit ([`FILL`]), and bits with no bit order
    /// ([`NO_ORDER`]), "" naming them.
    open: [Option<String>; 4],
    /// The first two fields of different bit order found that may share a
    /// byte, the earlier first.
    found: Option<(String, String)>,
    /// Whether values laid out as [`Order::LeYamcs`] are taken as filling
    /// octets from their least significant bit, and looked for in
    /// [`Mix::clash`]; otherwise they are most significant bit first, as
    /// their `lsb` says.
    fills: bool,
    /// The first value filling octets from the least significant bit and
    /// other thing found that may share a byte, the earlier first.
    clash: Option<(String, String)>,
    /// The first value filling octets from the least significant bit
    /// found.
    filled: Option<String>,
}

impl Mix {
    /// Records a field, or bits of no field, and whether it may share a
    /// byte with a field of the other bit order before it.
    ///
    /// # Arguments
    ///
    /// * `pos`  - Where it starts, in bits after a byte boundary; `None`
    ///            when unknown.
    /// * `bits` - Its size in bits; `None` when it varies.
    /// * `lsb`  - Whether it is least significant bit first; `None` for
    ///            bits that have no bit order, such as padding or a
    ///            FixedValueEntry.
    /// * `fill` - Whether it is laid out as [`Order::LeYamcs`].
    /// * `name` - Its name, for messages; "" for bits with no bit order.
    fn field(
        &mut self,
        pos: Option<i64>,
        bits: Option<i64>,
        lsb: Option<bool>,
        fill: bool,
        name: &str,
    ) {
        if bits == Some(0) {
            return;
        }
        let kind = match lsb {
            _ if fill && self.fills => FILL,
            Some(l) => usize::from(l),
            None => NO_ORDER,
        };
        if kind == FILL && self.filled.is_none() {
            self.filled = Some(name.to_string());
        }
        if pos != Some(0) {
            if let (Some(l), None, false) = (lsb, &self.found, kind == FILL) {
                if let Some(other) = &self.open[usize::from(!l)] {
                    self.found = Some((other.clone(), name.to_string()));
                }
            }
            // A value filling octets from their least significant bit
            // shares one only with others laid out so.
            let others: &[usize] = if kind == FILL {
                &[0, 1, NO_ORDER]
            } else {
                &[FILL]
            };
            if self.fills && self.clash.is_none() {
                if let Some(other) =
                    others.iter().find_map(|k| self.open[*k].as_ref())
                {
                    self.clash = Some((other.clone(), name.to_string()));
                }
            }
        }
        // Where its bits reach a later byte, that byte holds no earlier
        // field's.
        let fresh = matches!((pos, bits), (Some(p), Some(b)) if p + b >= 8);
        if fresh || pos == Some(0) {
            self.open = Default::default();
        }
        let end = pos.zip(bits).map(|(p, b)| (p + b).rem_euclid(8));
        if end == Some(0) {
            self.open = Default::default();
        } else {
            self.open[kind] = Some(name.to_string());
        }
    }

    /// Takes as the fields that may hold bits of the byte the walk is in
    /// those of either of two ways the walk may have gone.
    ///
    /// # Arguments
    ///
    /// * `other` - The fields of the other way.
    fn either(&mut self, other: &[Option<String>; 4]) {
        for (mine, theirs) in self.open.iter_mut().zip(other) {
            if mine.is_none() {
                mine.clone_from(theirs);
            }
        }
    }

    /// Takes the byte the walk is in as starting afresh, as at a byte
    /// boundary.
    ///
    /// # Arguments
    ///
    /// * `pos` - Where the walk is, in bits after a byte boundary; `None`
    ///           when unknown.
    fn moved(&mut self, pos: Option<i64>) {
        if pos == Some(0) {
            self.open = Default::default();
        }
    }
}

/// Says which bit order an encoding's bits are in.
///
/// # Arguments
///
/// * `e` - The encoding.
///
/// # Returns
///
/// Whether it is least significant bit first, or `None` for one that has
/// no bit order of its own: an array, an aggregate or transformed data.
fn lsb_of(e: &Encoding) -> Option<bool> {
    match e {
        Encoding::Int(i) => Some(i.lsb),
        Encoding::Float(f) => Some(f.lsb),
        Encoding::String(s) => Some(s.lsb),
        Encoding::Binary(b) => Some(b.lsb),
        _ => None,
    }
}

/// Says whether an encoding is laid out as [`Order::LeYamcs`], filling
/// octets from their least significant bit.
///
/// # Arguments
///
/// * `e` - The encoding.
///
/// # Returns
///
/// Whether it is.
fn fills(e: &Encoding) -> bool {
    match e {
        Encoding::Int(i) => i.order == Order::LeYamcs,
        Encoding::Float(f) => f.order == Order::LeYamcs,
        _ => false,
    }
}

/// Says whether a type holds binary data padded to whole bytes, as
/// `binary-span:whole-bytes` pads it (incomplete 6).
///
/// # Arguments
///
/// * `vt` - The type.
///
/// # Returns
///
/// Whether it does.
fn padded(vt: &VType) -> bool {
    match &vt.enc {
        // Data sized in bits at run time is padded where its size isn't
        // whole bytes.
        Encoding::Binary(e) if e.dyn_bits => {
            e.dyn_span == i64::from(tcsxtce::packet::SPAN_WHOLE)
        }
        Encoding::Binary(e) => e.pad > 0,
        Encoding::Array(e) => padded(&e.elem),
        Encoding::Aggregate(e) => e.members.iter().any(|m| padded(&m.vtype)),
        _ => false,
    }
}

/// Says whether a type holds a string whose size another value gives
/// (a `Variable` size with a `DynamicValue` or `DiscreteLookupList`) and
/// whose content a terminator or size tag ends within it, where that
/// size may be more than the content and its terminator or tag take:
/// space no entry occupies (undefined 6). A size that can't exceed the
/// terminator or tag alone leaves none.
///
/// # Arguments
///
/// * `vt` - The type.
///
/// # Returns
///
/// Whether it does.
fn leftover(vt: &VType) -> bool {
    match &vt.enc {
        Encoding::String(e) if e.dyn_.is_some() => {
            let ends = match (&e.terminator, e.size_tag_bits) {
                (Some(t), _) => 8 * t.len() as i64,
                (None, Some(tag)) => tag,
                (None, None) => return false,
            };
            e.max_bits > ends
        }
        Encoding::Array(e) => leftover(&e.elem),
        Encoding::Aggregate(e) => e.members.iter().any(|m| leftover(&m.vtype)),
        _ => false,
    }
}

/// The most ways of including a packet's conditional entries that
/// [`fully_occupied`] looks at; beyond it, a gap a location may leave is
/// taken as one no later entry fills, as [`MANY_INCLUSIONS`] says. The
/// manual's Limitations name the number, as [`MANY_INCLUSIONS`] does.
const MAX_INCLUSIONS: usize = 4096;

/// What [`unused_bits`] calls a gap a location may leave in a packet with
/// more than [`MAX_INCLUSIONS`] ways of including its conditional
/// entries, which [`fully_occupied`] doesn't look through for a later
/// entry that fills it.
pub(crate) const MANY_INCLUSIONS: &str =
    "a gap a location may leave, as tcs-xtce looks for later entries that \
     fill such gaps only in a packet with at most 4096 ways of including \
     its conditional entries, and this one has more (see Limitations in \
     the manual)";

/// What [`unused_bits`] calls a gap a location may leave.
const GAP: &str = "a gap a location may leave";

/// Says whether every bit of a packet up to its last whole byte belongs
/// to an entry, where the positions and sizes of its entries don't
/// depend on the data, whatever the order the entries are listed in: a
/// location may skip bits that a later entry, placed back over them,
/// occupies. A packet with conditional entries must be so whichever of
/// them are included: each Cond outside a group included or left out,
/// and of each run of alternatives none or any one, as [`inclusions`]
/// lists them, even where criteria that exclude one another make some of
/// these impossible.
///
/// # Arguments
///
/// * `items` - The packet's items.
/// * `recs`  - The records of the model.
///
/// # Returns
///
/// Whether it is so; false where it depends on the data, the packet has
/// padding, alternatives laid over one another
/// (`--resolve-open dynamic-match:overlay`), or more than
/// [`MAX_INCLUSIONS`] ways of including its conditional entries.
fn fully_occupied(items: &[Item], recs: &Records) -> Occupied {
    match inclusions(items) {
        Some(ways) if ways.iter().all(|way| occupied(way, recs)) => {
            Occupied::Yes
        }
        Some(_) => Occupied::No,
        None if too_many(items) => Occupied::TooMany,
        None => Occupied::No,
    }
}

/// Whether every bit of a packet belongs to an entry, as
/// [`fully_occupied`] finds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Occupied {
    /// Every bit does, whichever conditional entries are included.
    Yes,
    /// Some may not, or the packet's layout can't be looked through.
    No,
    /// The packet has more than [`MAX_INCLUSIONS`] ways of including its
    /// conditional entries, more than are looked through.
    TooMany,
}

/// Says whether [`inclusions`] gives up on a packet's items because they
/// have more than [`MAX_INCLUSIONS`] ways of including its conditional
/// entries, rather than because they hold alternatives laid over one
/// another.
///
/// # Arguments
///
/// * `items` - The items.
///
/// # Returns
///
/// True if it is so.
fn too_many(items: &[Item]) -> bool {
    !overlaid(items)
}

/// Says whether items hold alternatives laid over one another, at any
/// depth of conditional entries.
///
/// # Arguments
///
/// * `items` - The items.
///
/// # Returns
///
/// True if they do.
fn overlaid(items: &[Item]) -> bool {
    items.iter().any(|it| match it {
        Item::Cond(c) => c.choice == Choice::Overlay || overlaid(&c.items),
        _ => false,
    })
}

/// Lists the ways of including a packet's conditional entries, each the
/// sequence of items, other than Conds, that encoding lays out when it
/// includes some: each Cond outside a group included or left out, and of
/// each run of alternatives (Conds with the same nonzero group) none or
/// any one. Criteria are not looked at, so a way that they make
/// impossible may be listed.
///
/// # Arguments
///
/// * `items` - The items.
///
/// # Returns
///
/// The ways, or `None` if there are more than [`MAX_INCLUSIONS`], or
/// the items hold alternatives laid over one another
/// (`--resolve-open dynamic-match:overlay`), which don't follow one
/// another as the items of a way do.
fn inclusions(items: &[Item]) -> Option<Vec<Vec<&Item>>> {
    let mut ways: Vec<Vec<&Item>> = vec![Vec::new()];
    let mut i = 0;
    while i < items.len() {
        let Item::Cond(c) = &items[i] else {
            for way in &mut ways {
                way.push(&items[i]);
            }
            i += 1;
            continue;
        };
        // Each choice is what may come here: nothing, or one of the
        // ways of a Cond's own items.
        let mut choices: Vec<Vec<&Item>> = vec![Vec::new()];
        if c.group == 0 {
            choices.extend(inclusions(&c.items)?);
            i += 1;
        } else {
            if c.choice == Choice::Overlay {
                return None;
            }
            while let Some(Item::Cond(d)) = items.get(i) {
                if d.group != c.group {
                    break;
                }
                choices.extend(inclusions(&d.items)?);
                i += 1;
            }
        }
        if ways.len().saturating_mul(choices.len()) > MAX_INCLUSIONS {
            return None;
        }
        ways = ways
            .iter()
            .flat_map(|way| {
                choices.iter().map(move |ch| {
                    let mut w = way.clone();
                    w.extend(ch.iter().copied());
                    w
                })
            })
            .collect();
    }
    Some(ways)
}

/// Says whether every bit of a packet up to its last whole byte belongs
/// to an entry, for one way of including its conditional entries, as
/// [`fully_occupied`] does.
///
/// # Arguments
///
/// * `items` - The items laid out, as [`inclusions`] gives them: no
///             Conds.
/// * `recs`  - The records of the model.
///
/// # Returns
///
/// Whether it is so; false where it depends on the data, or the packet
/// has padding.
fn occupied(items: &[&Item], recs: &Records) -> bool {
    let mut pos = 0i64;
    let mut marks: HashMap<i64, i64> = HashMap::from([(0, 0)]);
    let mut spans: Vec<(i64, i64)> = Vec::new();
    for it in items {
        let bits = match it {
            Item::Mark(m) => {
                marks.insert(m.id, pos);
                continue;
            }
            Item::Seek(s) => {
                let Count::Int(off) = s.offset else {
                    return false;
                };
                if s.varies() {
                    return false;
                }
                let base = match s.from_start {
                    Some(m) => match marks.get(&m) {
                        Some(b) => *b,
                        None => return false,
                    },
                    None => pos,
                };
                pos = base + off - s.back;
                continue;
            }
            Item::Value(v) if v.assembled != 0 => 0,
            // A value with padding of its own leaves bits no entry
            // occupies.
            Item::Value(v)
                if v.local.get(recs).vtype.as_deref().is_some_and(padded) =>
            {
                return false;
            }
            Item::Value(v) => match fixed_bits(&v.local.get(recs).vt().clone())
            {
                Some(b) => b,
                None => return false,
            },
            Item::Fixed(f) if !f.varies() && matches!(f.gap, Count::Int(0)) => {
                f.max_bits()
            }
            Item::Require(_) | Item::Verify(_) => 0,
            // Padding, data-dependent layouts, transforms and the rest.
            _ => return false,
        };
        if pos < 0 {
            return false;
        }
        spans.push((pos, pos + bits));
        pos += bits;
    }
    spans.sort_unstable();
    let mut reach = 0;
    for (a, b) in spans {
        if a > reach {
            return false;
        }
        reach = reach.max(b);
    }
    reach % 8 == 0
}

/// Finds bits in a packet that may belong to no entry, which decoding
/// ignores under one reading of undefined 6 and checks are zero under
/// another: padding, the padding after binary data that isn't whole
/// bytes under `binary-span:whole-bytes`, gaps a location may leave, the
/// space left after a string within the size another value gives it
/// (see `leftover`), and the bits after the last entry in its byte.
/// Data a transform algorithm makes is outside it.
///
/// # Arguments
///
/// * `items` - The packet's items.
/// * `recs`  - The records of the model.
///
/// # Returns
///
/// What such bits are, or `None` if there are none.
pub(crate) fn unused_bits(
    items: &[Item],
    recs: &Records,
) -> Option<&'static str> {
    // Before the walk, which takes any location that may skip bits as a
    // gap, though a later entry may fill it.
    let occupied = fully_occupied(items, recs);
    if occupied == Occupied::Yes {
        return None;
    }
    if let Some(w) = unused_inside(items, recs) {
        // A gap that a later entry may fill, which the walk wasn't made.
        if w == GAP && occupied == Occupied::TooMany {
            return Some(MANY_INCLUSIONS);
        }
        return Some(w);
    }
    match packet_end(items, recs) {
        Some(Some(0)) => None,
        _ => Some(TAIL_BITS),
    }
}

/// What [`unused_bits`] calls the bits after a packet's last entry in its
/// byte.
pub(crate) const TAIL_BITS: &str = "bits after the last entry in its byte";

/// Finds where a packet's items end, in bits after a byte boundary.
///
/// # Arguments
///
/// * `items` - The packet's items.
/// * `recs`  - The records of the model.
///
/// # Returns
///
/// Where they end, `None` inside when unknown; `None` if the walk fails,
/// as [`check_aligned`] refuses.
fn packet_end(items: &[Item], recs: &Records) -> Option<Option<i64>> {
    let mut marks: HashMap<i64, Option<i64>> = HashMap::from([(0, Some(0))]);
    let mut mix = Mix::default();
    walk_aligned(items, Some(0), &mut marks, "", recs, &mut mix).ok()
}

/// Finds bits in a packet that may belong to no entry other than those
/// after its last entry in its byte: those of [`unused_bits`] but the
/// last.
///
/// # Arguments
///
/// * `items` - The packet's items.
/// * `recs`  - The records of the model.
///
/// # Returns
///
/// What such bits are, or `None` if there are none.
fn unused_inside(items: &[Item], recs: &Records) -> Option<&'static str> {
    /// Finds padding or a gap in a list of items.
    ///
    /// # Arguments
    ///
    /// * `items` - The items.
    /// * `recs`  - The records of the model.
    ///
    /// # Returns
    ///
    /// What it is, or `None`.
    fn walk(items: &[Item], recs: &Records) -> Option<&'static str> {
        for it in items {
            let found = match it {
                Item::Pad(_) | Item::Fill(_) | Item::TailPad(_) => {
                    Some("padding")
                }
                Item::Value(v)
                    if v.local
                        .get(recs)
                        .vtype
                        .as_deref()
                        .is_some_and(padded) =>
                {
                    Some("padding after binary data that isn't whole bytes")
                }
                Item::Value(v)
                    if v.local
                        .get(recs)
                        .vtype
                        .as_deref()
                        .is_some_and(leftover) =>
                {
                    Some(
                        "space left after a string within the size another \
                         value gives it",
                    )
                }
                // Only a move back from the previous entry's end, or
                // none, leaves no gap.
                Item::Seek(s) => match (&s.from_start, &s.offset) {
                    (None, Count::Int(off))
                        if !s.varies() && off - s.back <= 0 =>
                    {
                        None
                    }
                    _ => Some(GAP),
                },
                Item::EndSeek(_) | Item::NextSeek(_) | Item::TailSeek(_) => {
                    Some(GAP)
                }
                Item::Cond(c) => walk(&c.items, recs),
                _ => None,
            };
            if found.is_some() {
                return found;
            }
        }
        None
    }
    walk(items, recs)
}

/// Says how the bits after a packet's last entry in its byte are laid
/// out: whether that byte holds a value that fills octets from their
/// least significant bit, as `--resolve-open
/// partial-byte-order:lsb-first-fill` reads undefined 3 and
/// `--match-implementation partial-byte-order:yamcs` copies Yamcs, so
/// that the bits after it are the byte's most significant ones, or bits
/// placed from the byte's most significant bit, so that they are its
/// least significant ones. Compiling the document refuses a byte that
/// may hold both.
///
/// # Arguments
///
/// * `items` - The packet's items.
/// * `recs`  - The records of the model.
///
/// # Returns
///
/// `Some(true)` if the byte holds such a value; `Some(false)` if it holds
/// none, or the packet ends on a byte boundary; `None` if it may hold
/// either, or if the walk fails, as compiling the document refuses.
pub fn tail_fill(items: &[Item], recs: &Records) -> Option<bool> {
    let mut marks: HashMap<i64, Option<i64>> = HashMap::from([(0, Some(0))]);
    let mut mix = Mix {
        fills: true,
        ..Mix::default()
    };
    let end =
        walk_aligned(items, Some(0), &mut marks, "", recs, &mut mix).ok()?;
    if end == Some(0) {
        return Some(false);
    }
    let fill = mix.open[FILL].is_some();
    let other = mix
        .open
        .iter()
        .enumerate()
        .any(|(k, o)| k != FILL && o.is_some());
    match (fill, other) {
        (true, true) => None,
        (f, _) => Some(f),
    }
}

/// Says where a type holds binary data of a fixed size that isn't whole
/// bytes, whose span `binary-span` reads (incomplete 6).
///
/// # Arguments
///
/// * `vt` - The type.
///
/// # Returns
///
/// `None` if it holds none; `Some(true)` if such data are its last bits,
/// nothing of the value after them; `Some(false)` if more of the value
/// follows such data.
fn partial_binary_end(vt: &VType) -> Option<bool> {
    match &vt.enc {
        Encoding::Binary(e) if e.partial() => Some(true),
        Encoding::Array(e) => {
            let last = partial_binary_end(&e.elem)?;
            Some(last && matches!(e.count, Count::Int(1)))
        }
        Encoding::Aggregate(e) => {
            let n = e.members.len();
            let mut out = None;
            for (i, m) in e.members.iter().enumerate() {
                if let Some(last) = partial_binary_end(&m.vtype) {
                    if !last || i + 1 != n {
                        return Some(false);
                    }
                    out = Some(true);
                }
            }
            out
        }
        _ => None,
    }
}

/// Finds binary data of a fixed size that isn't whole bytes on which
/// `binary-span`'s readings, its SizeInBits exactly or rounded up to
/// whole bytes, would lay out the packet differently (incomplete 6):
/// such data with anything but a Mark or criteria after it in the
/// packet, or in a packet whose last entry is placed from its end, or in
/// transformed data, whose size the transform measures. Data that ends
/// the packet is the same under both, the packet being sent in whole
/// bytes. A container's SizeInBits that covers such data is refused
/// where the padding to it is made ([`super::Compiler::size_pad`]).
///
/// # Arguments
///
/// * `items` - The packet's items.
/// * `recs`  - The records of the model.
///
/// # Returns
///
/// The name of the value that holds such data, or `None`.
pub(crate) fn binary_span_differs(
    items: &[Item],
    recs: &Records,
) -> Option<String> {
    /// Walks items.
    ///
    /// # Arguments
    ///
    /// * `items` - The items.
    /// * `after` - Whether anything is laid out after them, or the
    ///             packet's end places an entry.
    /// * `recs`  - The records of the model.
    ///
    /// # Returns
    ///
    /// As [`binary_span_differs`]'s.
    fn walk(items: &[Item], after: bool, recs: &Records) -> Option<String> {
        for (i, it) in items.iter().enumerate() {
            let later = after
                || items[i + 1..]
                    .iter()
                    .any(|x| !matches!(x, Item::Mark(_) | Item::Require(_)));
            let found = match it {
                Item::Value(v) if v.assembled == 0 => {
                    let l = v.local.get(recs);
                    // A raw segment's field holds bits the segment entry
                    // gives, not a binary encoding's.
                    let raw = l.key.contains("#segment");
                    match l.vtype.as_ref().and_then(|vt| partial_binary_end(vt))
                    {
                        Some(last) if !raw && (later || !last) => {
                            Some(l.name.clone())
                        }
                        _ => None,
                    }
                }
                Item::Cond(c) => walk(&c.items, later, recs),
                Item::Transform(t) => walk(&t.get(recs).items, true, recs),
                _ => None,
            };
            if found.is_some() {
                return found;
            }
        }
        None
    }
    let from_end = items.iter().any(|it| matches!(it, Item::TailSeek(_)));
    walk(items, from_end, recs)
}

/// Says whether items hold binary data of a fixed size that isn't whole
/// bytes, other than a raw segment's field, whose span `binary-span`
/// reads (incomplete 6).
///
/// # Arguments
///
/// * `items` - The items.
/// * `recs`  - The records of the model.
///
/// # Returns
///
/// The name of the value that holds such data, or `None`.
pub(crate) fn partial_binary_in(
    items: &[Item],
    recs: &Records,
) -> Option<String> {
    for it in items {
        let found = match it {
            Item::Value(v) if v.assembled == 0 => {
                let l = v.local.get(recs);
                let held =
                    l.vtype.as_ref().and_then(|vt| partial_binary_end(vt));
                (held.is_some() && !l.key.contains("#segment"))
                    .then(|| l.name.clone())
            }
            Item::Cond(c) => partial_binary_in(&c.items, recs),
            Item::Transform(t) => partial_binary_in(&t.get(recs).items, recs),
            _ => None,
        };
        if found.is_some() {
            return found;
        }
    }
    None
}

/// How a packet's entries may overlap, as [`may_overlap`] finds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Overlap {
    /// A location from the start of a container, the previous entry or
    /// the next may place an entry back over bits already placed.
    Location,
    /// An entry located a fixed distance from the end of a packet whose
    /// size varies, with bits placed before it, lies over them in a packet
    /// too short to hold both: the packet's end, which places it, is known
    /// only from the packet.
    PacketEnd,
}

/// Says whether a packet's entries may overlap: whether a location the
/// `overlap` issue governs may place an entry before the furthest bit
/// already placed, found from the positions the items give when they
/// don't depend on the data, and assumed when they do.
///
/// # Arguments
///
/// * `items` - The packet's items.
/// * `recs`  - The records of the model.
///
/// # Returns
///
/// How they may, the first way found; `None` if they may not.
pub(crate) fn may_overlap(items: &[Item], recs: &Records) -> Option<Overlap> {
    /// Where the walk is.
    struct State {
        /// The position, when known.
        pos: Option<i64>,
        /// The furthest bit placed, when known.
        end: Option<i64>,
        /// Whether the position is the furthest bit placed.
        at_end: bool,
        /// Where each Mark is, when known.
        marks: HashMap<i64, Option<i64>>,
        /// After entries that values place back from the next entry's
        /// place: the Mark that place is from, and the furthest bit placed
        /// otherwise, `i64::MIN` for none. The furthest bit placed is then
        /// no further on than the greater of that bit and the next entry's
        /// place, as those entries end no later than it starts.
        capped: Option<(i64, i64)>,
    }
    /// Moves the position, keeping the furthest bit.
    ///
    /// # Arguments
    ///
    /// * `st`  - The state.
    /// * `pos` - The new position.
    fn go(st: &mut State, pos: Option<i64>) {
        st.pos = pos;
        st.end = if st.at_end {
            pos
        } else {
            st.end.zip(pos).map(|(e, p)| e.max(p))
        };
    }
    /// Walks items.
    ///
    /// # Arguments
    ///
    /// * `st`    - The state.
    /// * `items` - The items.
    /// * `recs`  - The records of the model.
    ///
    /// # Returns
    ///
    /// How they may overlap, or `None`.
    fn walk(st: &mut State, items: &[Item], recs: &Records) -> Option<Overlap> {
        // The group of alternatives laid over one another being walked,
        // and the position, furthest bit and whether they are one where
        // they start.
        let mut over: Option<(i64, Option<i64>, Option<i64>, bool)> = None;
        for it in items {
            match it {
                // Each starts where the group does, as though the others
                // weren't there, and the group ends where the furthest
                // taken does.
                Item::Cond(c) if c.choice == Choice::Overlay => {
                    let o = match over {
                        Some(o) if o.0 == c.group => o,
                        _ => (c.group, st.pos, st.end, st.at_end),
                    };
                    over = Some(o);
                    (st.pos, st.end, st.at_end) = (o.1, o.2, o.3);
                    if let Some(o) = walk(st, &c.items, recs) {
                        return Some(o);
                    }
                    st.at_end = true;
                    go(st, None);
                }
                Item::Seek(s) => {
                    let base = match s.from_start {
                        None => st.pos,
                        Some(m) => st.marks.get(&m).copied().flatten(),
                    };
                    let delta = match s.offset {
                        Count::Int(off) if !s.varies() => Some(off - s.back),
                        _ => None,
                    };
                    let target = base.zip(delta).map(|(b, d)| b + d);
                    // The next entry's place, after entries values place
                    // back from it, lies over none of them; only the bits
                    // placed otherwise can be after it (the user's
                    // decision Q-200-1, 2026-12-30).
                    let capped = match (st.capped, s.from_start) {
                        (Some((m, c)), Some(f)) if m == f => {
                            st.capped = None;
                            Some(c)
                        }
                        _ => None,
                    };
                    // A Seek that always goes ahead fails at run time
                    // under every reading.
                    let fine = s.ahead
                        || match (s.from_start, capped) {
                            (Some(_), Some(i64::MIN)) => true,
                            (Some(_), Some(c)) => {
                                target.is_some_and(|t| t >= c)
                            }
                            (None, _) => {
                                st.at_end && delta.is_some_and(|d| d >= 0)
                            }
                            (Some(_), None) => {
                                target.zip(st.end).is_some_and(|(t, e)| t >= e)
                            }
                        };
                    if !fine {
                        return Some(Overlap::Location);
                    }
                    if s.before_next {
                        // Its entry starts no earlier than the position,
                        // which fails at run time otherwise, and ends no
                        // later than the next entry starts.
                        let other =
                            if st.at_end { Some(i64::MIN) } else { st.end };
                        st.capped = match (s.from_start, other) {
                            (Some(m), Some(o)) => {
                                let c = st.capped.map_or(o, |(_, c)| c.max(o));
                                Some((m, c))
                            }
                            _ => None,
                        };
                    }
                    st.at_end = true;
                    go(st, target);
                }
                Item::Mark(m) => {
                    st.marks.insert(m.id, st.pos);
                }
                Item::Value(v) => {
                    let bits = if v.assembled != 0 {
                        Some(0)
                    } else {
                        fixed_bits(&v.local.get(recs).vt().clone())
                    };
                    go(st, st.pos.zip(bits).map(|(p, b)| p + b));
                }
                Item::Cond(c) => {
                    let (pos, end, at_end) = (st.pos, st.end, st.at_end);
                    let capped = st.capped;
                    if let Some(o) = walk(st, &c.items, recs) {
                        return Some(o);
                    }
                    if st.capped != capped {
                        // Entries values place back from the next entry's
                        // place, under a condition: where it doesn't hold,
                        // the bits placed before them are the furthest.
                        let before = match capped {
                            Some((_, c)) => Some(c),
                            None => end,
                        };
                        st.capped = st
                            .capped
                            .zip(before)
                            .map(|((m, c), b)| (m, c.max(b)));
                    }
                    if st.pos != pos {
                        st.at_end = st.at_end && at_end;
                        go(st, None);
                    }
                }
                // An entry located a fixed distance from the end of a
                // packet whose size varies lies over the bits before it in
                // a packet too short for both, unless nothing is placed
                // before it, or it fails at run time under every reading,
                // as it does where a value gives the distance or its size
                // (the user's decision Q-333-1, 2026-12-27).
                Item::TailSeek(t) => {
                    if !t.ahead && st.end != Some(0) {
                        return Some(Overlap::PacketEnd);
                    }
                    st.at_end = true;
                    go(st, None);
                }
                // A check of a size moves nothing (union-size:
                // declared-size).
                Item::Fill(f) if !f.fit.pads() => {}
                Item::Fill(_) | Item::Transform(_) => {
                    st.at_end = true;
                    go(st, None);
                }
                Item::Fixed(f) if f.varies() => go(st, None),
                other => {
                    let b = own_bits(other, recs);
                    go(st, st.pos.map(|p| p + b));
                }
            }
        }
        None
    }
    let mut st = State {
        pos: Some(0),
        end: Some(0),
        at_end: true,
        marks: HashMap::from([(0, Some(0))]),
        capped: None,
    };
    walk(&mut st, items, recs)
}

/// Checks a list of items for `check_aligned`, and records where its
/// Marks are.
///
/// # Arguments
///
/// * `items`  - The items.
/// * `pos`    - Where they start, in bits after a byte boundary; `None` when
///              unknown.
/// * `marks`  - Where each Mark is, the same way.
/// * `where_` - What the packet is, for error messages.
/// * `recs`   - The records of the model.
/// * `mix`    - What it finds of fields of different bit order in one
///              byte.
///
/// # Returns
///
/// Where they end, the same way.
///
/// # Errors
///
/// Unsupported, if transformed data in them may not start on a byte
/// boundary.
fn walk_aligned(
    items: &[Item],
    mut pos: Option<i64>,
    marks: &mut HashMap<i64, Option<i64>>,
    where_: &str,
    recs: &Records,
    mix: &mut Mix,
) -> Result<Option<i64>> {
    let m8 = |v: i64| v.rem_euclid(8);
    let (mut group, mut start) = (0i64, Some(0i64));
    let mut start_open: [Option<String>; 4] = Default::default();
    for it in items {
        if let Item::Cond(c) = it {
            if c.group != 0 {
                // Alternatives each start where the first does.
                if c.group != group {
                    group = c.group;
                    start = pos;
                    start_open.clone_from(&mix.open);
                }
                let taken =
                    std::mem::replace(&mut mix.open, start_open.clone());
                let after =
                    walk_aligned(&c.items, start, marks, where_, recs, mix)?;
                mix.either(&taken);
                pos = if after == start { pos } else { None };
                continue;
            }
        }
        group = 0;
        match it {
            Item::Cond(c) => {
                // It may be absent.
                let before = mix.open.clone();
                let after =
                    walk_aligned(&c.items, pos, marks, where_, recs, mix)?;
                mix.either(&before);
                pos = if after == pos { pos } else { None };
            }
            Item::Mark(m) => {
                marks.insert(m.id, pos);
            }
            Item::Seek(s) => {
                let base = match s.from_start {
                    None => pos,
                    Some(m) => marks.get(&m).copied().flatten(),
                };
                pos = match (base, &s.offset) {
                    (Some(b), Count::Int(off)) if !s.varies() => {
                        Some(m8(b + off - s.back))
                    }
                    _ => None,
                };
                mix.moved(pos);
            }
            // A check of a size moves nothing (union-size:
            // declared-size).
            Item::Fill(f) if !f.fit.pads() => {}
            Item::Fill(f) => {
                let base = marks.get(&f.start).copied().flatten();
                let end = match (base, &f.size) {
                    (Some(b), Count::Int(size)) => Some(m8(b + size)),
                    // A size in whole bytes keeps the alignment.
                    (Some(b), Count::Dyn(d)) if whole_bytes(d) => Some(m8(b)),
                    _ => None,
                };
                // Where entries may run past the size, the container ends
                // at the size or after them: known only where both agree.
                pos = if f.fit == Fit::Floor && end != pos {
                    None
                } else {
                    end
                };
                mix.moved(pos);
            }
            Item::Value(v) => {
                if v.assembled == 0 {
                    let l = v.local.get(recs);
                    pos = advance(l.vt(), pos, &l.name, where_, recs, mix)?;
                }
            }
            // The packet ends on a byte boundary, the end of the data
            // when decoding and where encoding moves the entry to put it,
            // so a fixed distance back from it gives the position.
            Item::TailSeek(t) if t.spans.is_empty() && t.dists.is_empty() => {
                pos = Some(m8(-t.back));
                mix.moved(pos);
            }
            Item::EndSeek(_) | Item::TailSeek(_) => pos = None,
            Item::Fixed(f) if f.varies() => {
                mix.field(pos, None, None, false, "");
                // Repeats of whole bytes, whole bytes apart, keep the
                // alignment however many there are.
                let whole = f.bits % 8 == 0
                    && matches!(f.gap, Count::Int(g) if g % 8 == 0);
                pos = if whole { pos } else { None };
            }
            Item::Transform(t) => {
                let t = t.get(recs);
                if pos != Some(0) {
                    return misaligned(where_, &t.name);
                }
                walk_aligned(&t.items, Some(0), marks, where_, recs, mix)?;
                pos = if t.rest() { None } else { Some(0) };
                mix.moved(Some(0));
            }
            Item::Segment(s) => {
                // A segment of a value read from its segments.
                let s = s.get(recs);
                let l = s.local.get(recs);
                let enc = &l.vt().enc;
                let (lsb, fill) = (lsb_of(enc), fills(enc));
                mix.field(pos, Some(s.bits), lsb, fill, &l.name);
                pos = pos.map(|p| m8(p + s.bits));
            }
            other => {
                let bits = own_bits(other, recs);
                mix.field(pos, Some(bits), None, false, "");
                pos = pos.map(|p| m8(p + bits));
            }
        }
    }
    Ok(pos)
}

/// Says whether a size that a value gives is always a whole number of
/// bytes.
///
/// # Arguments
///
/// * `d` - The size.
///
/// # Returns
///
/// Whether it is: a LinearAdjustment whose slope and intercept are both
/// multiples of 8, or one that makes every value of its bound
/// DiscreteLookupList, the default too, a multiple of 8. One that
/// subtracts another value, or whose DiscreteLookupList isn't bound yet,
/// is taken to be able to give any number of bits.
pub(crate) fn whole_bytes(d: &DynSize) -> bool {
    let bytes = |y: f64| y.fract() == 0.0 && y % 8.0 == 0.0;
    if d.minus.is_some() || d.table.is_some() || !bytes(d.intercept) {
        return false;
    }
    match &d.lookup {
        Some(pairs) => pairs
            .iter()
            .map(|p| p.1)
            .chain([d.default])
            .all(|x| bytes(d.slope * x as f64 + d.intercept)),
        None => bytes(d.slope),
    }
}

/// Checks a value that may hold transformed data, for `check_aligned`.
///
/// # Arguments
///
/// * `vt`     - The value's type.
/// * `pos`    - Where it starts, in bits after a byte boundary; `None` when
///              unknown.
/// * `name`   - The value's name, for error messages.
/// * `where_` - What the packet is, for error messages.
/// * `recs`   - The records of the model.
/// * `mix`    - What it finds of fields of different bit order in one
///              byte.
///
/// # Returns
///
/// Where it ends, the same way.
///
/// # Errors
///
/// Unsupported, if transformed data in it may not start on a byte
/// boundary.
fn advance(
    vt: &VType,
    mut pos: Option<i64>,
    name: &str,
    where_: &str,
    recs: &Records,
    mix: &mut Mix,
) -> Result<Option<i64>> {
    let m8 = |v: i64| v.rem_euclid(8);
    let refuse = || misaligned(where_, name);
    match &vt.enc {
        // A repeated container's copy, measured by its entries.
        Encoding::Aggregate(e) if e.body.is_some() => {
            let b = e.body.as_ref().expect("a copy's entries");
            if b.aligned && pos != Some(0) {
                return refuse();
            }
            let mut marks = HashMap::from([(b.start, pos)]);
            walk_aligned(&b.items, pos, &mut marks, where_, recs, mix)?;
            Ok(match (pos, b.end8) {
                (Some(p), Some(x)) => Some(m8(p + x)),
                _ => None,
            })
        }
        Encoding::Aggregate(e) => {
            for m in &e.members {
                pos = advance(&m.vtype, pos, name, where_, recs, mix)?;
            }
            Ok(pos)
        }
        Encoding::Array(e) => {
            let gap = match e.gap {
                Count::Int(g) => Some(g),
                Count::Dyn(_) => None,
            };
            if let (Count::Int(n), Some(g)) = (&e.count, gap) {
                for _ in 0..*n {
                    pos = advance(&e.elem, pos, name, where_, recs, mix)?;
                    mix.field(pos, Some(g), None, false, "");
                    pos = pos.map(|p| m8(p + g));
                }
                return Ok(match pos {
                    Some(p) if *n != 0 => Some(m8(p - g)),
                    _ => None,
                });
            }
            // Elements that keep the alignment keep it however many there
            // are. There may be none, or more than one, so a second element
            // after the first is looked at too, for bits of the two in one
            // byte.
            let before = mix.open.clone();
            let first = advance(&e.elem, pos, name, where_, recs, mix)?;
            let next = first.zip(gap).map(|(f, g)| m8(f + g));
            mix.field(first, gap, None, false, "");
            advance(&e.elem, next, name, where_, recs, mix)?;
            mix.either(&before);
            let step = match (first, gap, pos) {
                (Some(f), Some(g), Some(p)) => Some(m8(f - p + g)),
                _ => None,
            };
            if step == Some(0) {
                return Ok(pos);
            }
            for t in tree(&e.elem) {
                let xf = matches!(t.enc, Encoding::Xform(_))
                    || matches!(&t.enc, Encoding::Aggregate(a)
                        if a.body.as_ref().is_some_and(|b| b.aligned));
                if xf {
                    advance(&t, None, name, where_, recs, mix)?;
                }
            }
            Ok(None)
        }
        Encoding::Xform(_) => {
            if pos != Some(0) {
                return refuse();
            }
            Ok(Some(0))
        }
        // Data sized in bits at run time ends where its size says, unless
        // binary-span:whole-bytes rounds it up to whole bytes.
        Encoding::Binary(e) if e.dyn_bits => {
            mix.field(pos, None, lsb_of(&vt.enc), fills(&vt.enc), name);
            let whole = e.dyn_span == i64::from(tcsxtce::packet::SPAN_WHOLE);
            Ok(if whole { pos } else { None })
        }
        e => {
            let bits = match fixed_bits(vt) {
                Some(b) => b,
                // Variable strings and binary data occupy whole bytes,
                // after a string's size tag.
                None => match e {
                    Encoding::String(s) => s.size_tag_bits.unwrap_or(0),
                    _ => 0,
                },
            };
            mix.field(pos, fixed_bits(vt), lsb_of(e), fills(e), name);
            Ok(pos.map(|p| m8(p + bits)))
        }
    }
}

/// Lists a type and every type inside it.
///
/// # Arguments
///
/// * `vt` - The type.
///
/// # Returns
///
/// The types, inner types first and this one last.
pub fn tree(vt: &std::sync::Arc<VType>) -> Vec<std::sync::Arc<VType>> {
    let mut out = Vec::new();
    match &vt.enc {
        Encoding::Array(e) => out.extend(tree(&e.elem)),
        Encoding::Aggregate(e) => {
            for m in &e.members {
                out.extend(tree(&m.vtype));
            }
        }
        _ => {}
    }
    out.push(vt.clone());
    out
}

impl super::Compiler<'_> {
    /// Rejects a concrete packet whose entries may overlap, as
    /// `overlap:reject` asks (see [`may_overlap`]), that may have fields
    /// of different bit order in one byte, as `mixed-bit-order:reject`
    /// asks (see [`mixed_bit_order`]), whose binary data that isn't whole
    /// bytes may be laid out two ways, as `binary-span:reject` asks (see
    /// [`binary_span_differs`]), that may have bits no entry occupies
    /// where its container or a base has an idlePattern other than 0, as
    /// `idle-pattern:reject` asks (contradictory 21), or that may have
    /// such bits at all, as `unused-bits:reject` asks (see
    /// [`unused_bits`]); and
    /// checks that binary data that takes the rest of the packet is its
    /// last entry (see [`check_rest_last`]).
    ///
    /// # Arguments
    ///
    /// * `node`   - The packet's node.
    /// * `where_` - What it is, for the message.
    ///
    /// # Errors
    ///
    /// Invalid, if it is rejected; as [`check_rest_last`]'s.
    pub(super) fn reject_layout(
        &self,
        node: &crate::dump::Shared<crate::model::Node>,
        where_: &str,
    ) -> Result<()> {
        if node.get(&self.recs).abstract_ {
            return Ok(());
        }
        self.layout_refusals(node, where_)
    }

    /// Makes the checks of [`Compiler::reject_layout`] of a packet, or of
    /// an abstract container or meta-command that nothing derives from or
    /// includes, laid out as a packet of its own so that what it holds is
    /// refused as a packet's is.
    ///
    /// # Arguments
    ///
    /// * `node`   - The packet.
    /// * `where_` - What it is, for the message.
    ///
    /// # Errors
    ///
    /// As [`Compiler::reject_layout`]'s.
    pub(super) fn layout_refusals(
        &self,
        node: &crate::dump::Shared<crate::model::Node>,
        where_: &str,
    ) -> Result<()> {
        let items = node.packet_items(&self.recs);
        check_rest_last(&items, where_, &self.recs)?;
        let yamcs = self.resolve.departs("partial-byte-order").is_some();
        if yamcs || self.resolve.is("partial-byte-order", "lsb-first-fill") {
            self.check_fills(&items, where_, yamcs)?;
        }
        if self.resolve.is("overlap", "reject") {
            let why = match may_overlap(&items, &self.recs) {
                Some(Overlap::Location) => {
                    "a location in it may place an entry back over bits \
                     already placed"
                }
                Some(Overlap::PacketEnd) => {
                    "an entry in it is located a fixed distance from the \
                     end of the packet, whose size varies, with bits placed \
                     before it, so that in a packet too short to hold both \
                     it lies over them"
                }
                None => "",
            };
            if !why.is_empty() {
                return crate::resolve::rejected(
                    "overlap",
                    where_,
                    &format!(
                        "{why}, which overwrites them by one reading and \
                         fails by another (undefined 8)"
                    ),
                );
            }
        }
        if self.resolve.is("mixed-bit-order", "reject") {
            if let Some((a, b)) = mixed_bit_order(&items, where_, &self.recs)? {
                return crate::resolve::rejected(
                    "mixed-bit-order",
                    where_,
                    &format!(
                        "{a} and {b} have different bitOrder and may share a \
                         byte, and XTCE doesn't say whether fields of \
                         different bit order may share one, nor how its \
                         bits are numbered if they do (undefined 2)"
                    ),
                );
            }
        }
        if self.resolve.is("binary-span", "reject") {
            if let Some(name) = binary_span_differs(&items, &self.recs) {
                return crate::resolve::rejected(
                    "binary-span",
                    where_,
                    &format!(
                        "{name} is binary data of a fixed size that isn't \
                         whole bytes with more of the packet after it, which \
                         starts after its SizeInBits by one reading and \
                         after the whole bytes that hold it by another \
                         (incomplete 6)"
                    ),
                );
            }
        }
        if self.resolve.is("idle-pattern", "reject") {
            let idle = node
                .chain(&self.recs)
                .into_iter()
                .find(|n| self.idle.contains(&n.index()));
            if let (Some(n), Some(what)) =
                (idle, unused_bits(&items, &self.recs))
            {
                return crate::resolve::rejected(
                    "idle-pattern",
                    where_,
                    &format!(
                        "container {} has an idlePattern other than 0, and \
                         the packet may have {what}, bits no entry occupies; \
                         the XTCE schema puts the idle pattern in such bits, \
                         while the Element Description makes it the pattern \
                         of a whole container sent when there is no \
                         telemetry, leaving them zero (contradictory 21)",
                        n.get(&self.recs).key
                    ),
                );
            }
        }
        if !self.resolve.is("unused-bits", "reject") {
            return Ok(());
        }
        match unused_bits(&items, &self.recs) {
            Some(what) => crate::resolve::rejected(
                "unused-bits",
                where_,
                &format!(
                    "it may have {what}, bits no entry occupies, which \
                     decoding ignores by one reading and requires to be \
                     zero by another (undefined 6)"
                ),
            ),
            None => Ok(()),
        }
    }
}

impl super::Compiler<'_> {
    /// Refuses a packet where a value that fills each octet from its least
    /// significant bit, as `--resolve-open partial-byte-order:lsb-first-fill`
    /// reads undefined 3 or `--match-implementation partial-byte-order:yamcs`
    /// copies Yamcs, may share an octet with anything not laid out so (see
    /// [`fill_clash`]), or, under `unused-bits:must-be-zero`, a packet with
    /// such a value and bits no entry occupies other than those after its
    /// last entry in its byte, such as padding or a gap a location leaves,
    /// which would be checked where the stream places them, where such a
    /// value's bits may be. The bits after the last entry are checked
    /// where the layout leaves them (see [`tail_fill`]), unless the byte
    /// may hold either kind of bits. Yamcs may take such a packet under
    /// the departure, but either thing's bits may then overwrite the
    /// other's, and tcs-xtce never copies behaviour that silently loses
    /// data.
    ///
    /// # Arguments
    ///
    /// * `items`  - The packet's items.
    /// * `where_` - What it is, for the message.
    /// * `yamcs`  - Whether the departure, not the reading, lays them out.
    ///
    /// # Errors
    ///
    /// Unsupported, if it is refused; as [`fill_clash`]'s.
    fn check_fills(
        &self,
        items: &[Item],
        where_: &str,
        yamcs: bool,
    ) -> Result<()> {
        let (a, b) = match fill_clash(items, where_, &self.recs)? {
            Some(found) => found,
            None => return Ok(()),
        };
        if let Some(b) = b {
            return unsupported(if yamcs {
                format!(
                    "{where_}: under \x02--match-implementation \
                     partial-byte-order:yamcs, {a} and {b} may share an \
                     octet, laid out from opposite ends of it (little-endian \
                     values from its least significant bit, as Yamcs lays \
                     them out, anything else from its most significant \
                     bit), so either may overwrite the other's bits; \
                     tcs-xtce refuses this, though Yamcs may not, since it \
                     loses data without saying so: move one of them to an \
                     octet boundary, make both little-endian, or leave the \
                     departure off"
                )
            } else {
                format!(
                    "{where_}: {a} and {b} may share an octet, but \
                     \x02--resolve-open partial-byte-order:lsb-first-fill \
                     fills each octet from its least significant bit, while \
                     anything else is placed from the octet's most \
                     significant bit, so either may overwrite the other's \
                     bits; such values may share octets only with each \
                     other: make each run of them start and end on an octet \
                     boundary, or give partial-byte-order another reading"
                )
            });
        }
        if !self.resolve.is("unused-bits", "must-be-zero") {
            return Ok(());
        }
        let Some(what) = unused_bits(items, &self.recs) else {
            return Ok(());
        };
        // The bits after the last entry in its byte are checked where the
        // layout leaves them: the byte's most significant bits after such
        // a value, its least significant ones after anything else.
        if what == TAIL_BITS && tail_fill(items, &self.recs).is_some() {
            return Ok(());
        }
        let (how, fix) = if yamcs {
            (
                "under \x02--match-implementation partial-byte-order:yamcs \
                 little-endian values fill",
                "leave the departure off",
            )
        } else {
            (
                "\x02--resolve-open partial-byte-order:lsb-first-fill fills",
                "partial-byte-order another reading",
            )
        };
        unsupported(format!(
            "{where_}: it may have {what}, bits no entry occupies, which \
             unused-bits:must-be-zero checks where the stream places them, \
             but {how} octets from their least significant bit, so the bits \
             checked may be {a}'s: give unused-bits another reading, or \
             {fix}"
        ))
    }
}

/// Checks that binary data that takes the rest of the packet
/// (`negative-size:rest-of-packet`) is the packet's last entry: only checks may
/// follow it.
///
/// # Arguments
///
/// * `items`  - The packet's items.
/// * `where_` - What the packet is, for error messages.
/// * `recs`   - The records of the model.
///
/// # Errors
///
/// Invalid, if an entry follows such data; unsupported, if such data is
/// in a transformed container's bytes.
pub(crate) fn check_rest_last(
    items: &[Item],
    where_: &str,
    recs: &Records,
) -> Result<()> {
    /// Walks items, saying whether such data was among them.
    ///
    /// # Arguments
    ///
    /// * `items`  - The items.
    /// * `seen`   - The name of such data already walked past, if any.
    /// * `where_` - What the packet is, for error messages.
    /// * `recs`   - The records of the model.
    ///
    /// # Returns
    ///
    /// The name of such data walked past, if any.
    ///
    /// # Errors
    ///
    /// As [`check_rest_last`]'s.
    fn walk(
        items: &[Item],
        mut seen: Option<String>,
        where_: &str,
        recs: &Records,
    ) -> Result<Option<String>> {
        for it in items {
            match it {
                Item::Require(_) | Item::Mark(_) | Item::Verify(_) => {}
                Item::Cond(c) => seen = walk(&c.items, seen, where_, recs)?,
                Item::Transform(t) => {
                    let inner = walk(&t.get(recs).items, None, where_, recs)?;
                    if inner.is_some() {
                        return unsupported(format!(
                            "{where_}: binary data of size -1, the rest of \
                             the packet, in a container's transformed bytes \
                             is not implemented"
                        ));
                    }
                    if let Some(name) = &seen {
                        return follows(name, where_);
                    }
                }
                Item::Value(v) => {
                    if let Some(name) = &seen {
                        return follows(name, where_);
                    }
                    let lc = v.local.get(recs);
                    if lc.vt().enc.takes_rest() {
                        seen = Some(lc.name.clone());
                    }
                }
                _ => {
                    if let Some(name) = &seen {
                        return follows(name, where_);
                    }
                }
            }
        }
        Ok(seen)
    }
    /// Refuses an entry after such data.
    ///
    /// # Arguments
    ///
    /// * `name`   - The data's name.
    /// * `where_` - What the packet is, for error messages.
    ///
    /// # Errors
    ///
    /// Invalid, always.
    fn follows(name: &str, where_: &str) -> Result<Option<String>> {
        invalid(format!(
            "{where_}: {name} is binary data of size -1, which \
             \x02--resolve-open negative-size:rest-of-packet reads as the rest \
             of the packet, but an entry follows it: make it the packet's \
             last entry, or give it a size"
        ))
    }
    walk(items, None, where_, recs).map(|_| ())
}

/// Gives a type whose binary data, sized by another value in bits, is
/// refused at once when that size isn't whole bytes, where more of the
/// value follows such data, as `binary-span:reject` asks (incomplete 6):
/// the readings then always lay the value out differently, wherever it
/// is in its packet. Data that ends the value is refused only where more
/// of the packet follows it, which the runtime's reader and writer find.
///
/// # Arguments
///
/// * `vt`   - The type.
/// * `last` - Whether nothing of the value follows `vt`'s bits.
///
/// # Returns
///
/// The type so marked, or `None` if nothing in it changes.
fn span_marked(vt: &VType, last: bool) -> Option<std::sync::Arc<VType>> {
    use std::sync::Arc;
    let enc = match &vt.enc {
        Encoding::Binary(e)
            if e.dyn_bits
                && !last
                && e.dyn_span == i64::from(tcsxtce::packet::SPAN_REJECT) =>
        {
            let mut e = e.clone();
            e.dyn_span = i64::from(tcsxtce::packet::SPAN_REJECT_NOW);
            Encoding::Binary(e)
        }
        Encoding::Array(e) => {
            let one = last && matches!(e.count, Count::Int(1));
            let elem = span_marked(&e.elem, one)?;
            let mut e = e.clone();
            e.elem = elem;
            Encoding::Array(e)
        }
        // A copy of a repeated container is laid out by its entries,
        // whose values are marked with them.
        Encoding::Aggregate(e) if e.body.is_none() => {
            let n = e.members.len();
            let mut changed = false;
            let mut e = e.clone();
            for (i, m) in e.members.iter_mut().enumerate() {
                if let Some(t) = span_marked(&m.vtype, last && i + 1 == n) {
                    m.vtype = t;
                    changed = true;
                }
            }
            if !changed {
                return None;
            }
            Encoding::Aggregate(e)
        }
        _ => return None,
    };
    Some(Arc::new(VType { enc, ..vt.clone() }))
}

impl super::Compiler<'_> {
    /// Marks the binary data whose size another value gives in bits that
    /// `binary-span:reject` refuses at once when that size isn't whole
    /// bytes (incomplete 6): where more of its own value follows it, and
    /// in transformed data, whose size the transform measures (see
    /// [`span_marked`]). The rest is refused by the runtime's reader and
    /// writer only where more of the packet follows it, its container's
    /// size covers it, or it is placed from the packet's end, which
    /// mirrors [`binary_span_differs`] for a fixed size when the packet is
    /// read (the user's decision Q-175-F2, 2026-12-30).
    pub(crate) fn mark_binary_spans(&mut self) {
        if !self.resolve.is("binary-span", "reject")
            || self.resolve.is("binary-partial", "reject")
        {
            return;
        }
        for n in self.order.clone() {
            let nb = n.get(&self.recs);
            let mut items = nb.items.clone();
            items.extend(nb.own_items.iter().cloned());
            self.mark_span_items(&items, false);
        }
    }

    /// Marks the values of items as [`Compiler::mark_binary_spans`]
    /// says.
    ///
    /// # Arguments
    ///
    /// * `items`    - The items.
    /// * `followed` - Whether more of a value they are in follows them,
    ///                or they are transformed.
    fn mark_span_items(&mut self, items: &[Item], followed: bool) {
        for it in items {
            match it {
                Item::Value(v) => {
                    let l = v.local;
                    let Some(vt) = l.get(&self.recs).vtype.clone() else {
                        continue;
                    };
                    // A list of copies: each copy's entries, followed by
                    // the next copy's unless there is only one.
                    if let Some((e, _, body)) = copy_parts(&vt) {
                        let one = matches!(e.count, Count::Int(1));
                        let body = body.items.clone();
                        self.mark_span_items(&body, followed || !one);
                        continue;
                    }
                    if let Some(t) = span_marked(&vt, !followed) {
                        l.get_mut(&mut self.recs).vtype = Some(t);
                    }
                }
                Item::Cond(c) => self.mark_span_items(&c.items, followed),
                Item::Transform(t) => {
                    let inner = t.get(&self.recs).items.clone();
                    self.mark_span_items(&inner, true);
                }
                _ => {}
            }
        }
    }
}
