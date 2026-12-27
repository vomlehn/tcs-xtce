//! The plan of a packet's codec that every generator renders in its own
//! language: what each of the compiled items asks of a reader or writer,
//! decided once so that the languages' codecs do the same thing, each
//! generator only writing it in its syntax.

use std::sync::Arc;

use tcsxtce_parse::compile::layout::overlay_bytes;
use tcsxtce_parse::dump::Shared;
use tcsxtce_parse::model::{
    and_text, copy_parts, walk, walk_copies, AggregateEnc, ArrayEnc, Check,
    Choice, Cond, CopyBody, CopyField, Count, DerivedPick, Encoding, Fill,
    Fixed, Index, Item, Lit, Local, Member, Mission, Node, PathStep, Records,
    Require, Seek, Segment, TailSeek, Term, Transform, TrialError, VType,
    Value, TRIAL_ERROR,
};

use super::common::{
    candidates, contenders, counted, derived_pick, tried, written,
};

/// Seals [`ReadItems`] and [`WriteItems`]: only this crate's generators
/// implement them, so that a kind of item added later can add a method to
/// them without breaking anything outside it.
mod sealed {
    /// What only this crate's generators are.
    pub trait Sealed {}
}

/// Where a decoder puts a value it reads, or a decoder or encoder the
/// position of a checksum field.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Store {
    /// In a local declared where it is read or written.
    Declare,
    /// In a local declared before the include condition it is inside,
    /// which then says the value is present.
    Assign,
}

/// Gives where a value, or a checksum field's position, is put.
///
/// # Arguments
///
/// * `nested` - Whether it is inside an include condition.
///
/// # Returns
///
/// [`Store::Assign`] inside one, [`Store::Declare`] outside.
fn store(nested: bool) -> Store {
    if nested {
        Store::Assign
    } else {
        Store::Declare
    }
}

/// Lists the values an include condition holds, through the conditions
/// and transforms inside it, which are declared before it: none for a
/// condition inside another, whose outermost declares them.
///
/// # Arguments
///
/// * `recs`   - The records of the model.
/// * `c`      - The condition.
/// * `nested` - Whether it is inside another.
///
/// # Returns
///
/// The values.
fn cond_values<'m>(
    recs: &'m Records,
    c: &'m Cond,
    nested: bool,
) -> Vec<&'m Local> {
    if nested {
        return Vec::new();
    }
    walk(&c.items, true, recs)
        .into_iter()
        .filter_map(|it| match it {
            Item::Value(v) => Some(v.local.get(recs)),
            _ => None,
        })
        .collect()
}

/// Lists the checksum fields among some values.
///
/// # Arguments
///
/// * `values` - The values.
///
/// # Returns
///
/// The fields.
fn checksums<'m>(values: &[&'m Local]) -> Vec<&'m Local> {
    values.iter().copied().filter(|l| l.checksum).collect()
}

/// Says whether a check is verified when decoding, or computed when
/// encoding, only if its field is there: a field with an include
/// condition (its own, or that of a container holding it), which is
/// absent when the condition doesn't hold, and then nothing is checked
/// or computed. Its position, which the condition's outermost declares
/// (see [`ReadCond::positions`] and [`WriteCond::positions`]), says
/// whether it is there.
///
/// # Arguments
///
/// * `c`    - The check.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// True if it is checked or computed only when its field is there.
pub fn guarded(c: &Check, recs: &Records) -> bool {
    c.local.get(recs).optional
}

/// How a decoder reads one value.
#[non_exhaustive]
#[derive(Debug, Clone, Copy)]
pub struct ReadValue<'m> {
    /// The value.
    pub local: &'m Local,
    /// Whether to note the packet reader's position first, where a
    /// checksum's field is. A checksum field assembled from segments is
    /// where its first segment is, which a Mark before it notes.
    pub record_pos: bool,
    /// The bits of its encoding if it is assembled from the segments
    /// read before it, which it is then read from.
    pub assembled: Option<i64>,
    /// Where it is put.
    pub store: Store,
}

/// Plans how a decoder reads a value.
///
/// # Arguments
///
/// * `recs`   - The records of the model.
/// * `v`      - The value.
/// * `nested` - Whether it is inside an include condition.
///
/// # Returns
///
/// The plan.
pub fn read_value<'m>(
    recs: &'m Records,
    v: &'m Value,
    nested: bool,
) -> ReadValue<'m> {
    let local = v.local.get(recs);
    ReadValue {
        local,
        // One assembled from segments is where its first is, which a Mark
        // notes.
        record_pos: local.checksum && v.assembled == 0,
        assembled: (v.assembled != 0).then_some(v.assembled),
        store: store(nested),
    }
}

/// A list of copies of a repeated container, which codecs decode and
/// encode each copy of by its entries.
#[non_exhaustive]
#[derive(Debug, Clone, Copy)]
pub struct Copies<'m> {
    /// The list.
    pub local: &'m Local,
    /// The list's encoding: its count, and the bits between copies.
    pub array: &'m ArrayEnc,
    /// The copy's aggregate encoding, whose members the copy holds.
    pub agg: &'m AggregateEnc,
    /// The copy's entries.
    pub body: &'m CopyBody,
    /// Where decoding puts the list.
    pub store: Store,
}

/// Lists the transforms among items, those of the copies of repeated
/// containers among them too, each once: those whose buffers a decoding
/// or encoding function begins with.
///
/// # Arguments
///
/// * `items` - The items.
/// * `recs`  - The records of the model.
///
/// # Returns
///
/// The transforms, in order, one for each Mark they start at.
pub fn all_transforms<'m>(
    items: &[Item],
    recs: &'m Records,
) -> Vec<&'m Transform> {
    let mut out: Vec<&'m Transform> = Vec::new();
    add_transforms(items, recs, &mut out);
    out
}

/// Adds the transforms among items to a list, as [`all_transforms`]
/// gives them.
///
/// # Arguments
///
/// * `items` - The items.
/// * `recs`  - The records of the model.
/// * `out`   - The list.
fn add_transforms<'m>(
    items: &[Item],
    recs: &'m Records,
    out: &mut Vec<&'m Transform>,
) {
    for it in walk(items, true, recs) {
        match it {
            Item::Transform(t) => {
                let t = t.get(recs);
                if !out.iter().any(|o| o.start == t.start) {
                    out.push(t);
                }
            }
            Item::Value(v) => {
                let l = v.local.get(recs);
                if let Some((_, _, b)) = l.vtype.as_deref().and_then(copy_parts)
                {
                    add_transforms(&b.items, recs, out);
                }
            }
            _ => {}
        }
    }
}

/// Plans the decoding or encoding of a list of copies of a repeated
/// container, if a value is one.
///
/// # Arguments
///
/// * `recs`   - The records of the model.
/// * `v`      - The value.
/// * `nested` - Whether it is inside an include condition.
///
/// # Returns
///
/// The plan, or `None` if the value is no such list.
pub fn copies<'m>(
    recs: &'m Records,
    v: &'m Value,
    nested: bool,
) -> Option<Copies<'m>> {
    let local = v.local.get(recs);
    let (array, agg, body) = copy_parts(local.vtype.as_deref()?)?;
    Some(Copies {
        local,
        array,
        agg,
        body,
        store: store(nested),
    })
}

/// Where an include condition stands among alternatives whose criteria
/// may hold together. Those tried in order take the first whose criteria
/// hold: a flag that one was taken is declared before the first, set in
/// each but the last, and tested by each but the first. Those laid over
/// one another take each whose criteria hold, from where the first
/// starts, the group ending where the furthest taken ends (see
/// [`Overlaid`]).
#[non_exhaustive]
#[derive(Debug, Clone, Copy)]
pub struct Alternative {
    /// The group's id, which names its flag or its positions.
    pub group: i64,
    /// Whether it is the group's first, before which the flag or the
    /// positions are declared.
    pub first: bool,
    /// Whether it is the group's last, which needn't set the flag, and
    /// after which a group laid over one another ends.
    pub last: bool,
    /// For alternatives laid over one another, the bytes encoding saves
    /// while it lays one over those taken before it (see
    /// [`overlay_bytes`]); `None` for those tried in order.
    pub overlay: Option<i64>,
}

/// The names an alternative laid over others uses (`--resolve-open
/// dynamic-match:overlay`), and where it stands in its group.
#[non_exhaustive]
#[derive(Debug, Clone)]
pub struct Overlaid {
    /// Where the group starts, in bits.
    pub start: String,
    /// Where the furthest alternative taken so far ends, in bits.
    pub far: String,
    /// The bytes encoding saves while it lays one.
    pub saved: String,
    /// How many bytes those are.
    pub bytes: i64,
    /// Whether it is the group's first, before which the names are
    /// declared.
    pub first: bool,
    /// Whether it is the group's last, after which the group ends.
    pub last: bool,
}

impl Alternative {
    /// Gives what an alternative laid over others uses, if it is one.
    ///
    /// # Arguments
    ///
    /// * `a` - Where the condition stands, if it is an alternative.
    ///
    /// # Returns
    ///
    /// Its names, or `None` if it isn't laid over others.
    pub fn overlaid(a: Option<Alternative>) -> Option<Overlaid> {
        let a = a?;
        let g = a.group;
        a.overlay.map(|bytes| Overlaid {
            start: format!("ov{g}"),
            far: format!("ovf{g}"),
            saved: format!("ovs{g}"),
            bytes,
            first: a.first,
            last: a.last,
        })
    }

    /// Gives an alternative tried in order, dropping one laid over others.
    ///
    /// # Arguments
    ///
    /// * `a` - Where the condition stands, if it is an alternative.
    ///
    /// # Returns
    ///
    /// It, if it is one tried in order.
    fn ordered(a: Option<Alternative>) -> Option<Alternative> {
        a.filter(|a| a.overlay.is_none())
    }

    /// Gives the statement, if any, that comes before an alternative tried
    /// in order: the flag's declaration, before the first.
    ///
    /// # Arguments
    ///
    /// * `declare` - Formats the declaration of a flag, false, given its
    ///               name.
    ///
    /// # Returns
    ///
    /// The statement, if any.
    pub fn before(
        a: Option<Alternative>,
        declare: impl Fn(&str) -> String,
    ) -> Option<String> {
        Self::ordered(a)
            .filter(|a| a.first)
            .map(|a| declare(&a.flag()))
    }

    /// Gives the flag's name.
    ///
    /// # Returns
    ///
    /// The name.
    pub fn flag(&self) -> String {
        format!("alt{}", self.group)
    }

    /// Gives the test that no alternative before it was taken, if any:
    /// none for the first.
    ///
    /// # Arguments
    ///
    /// * `a`   - Where the condition stands, if it is an alternative.
    /// * `not` - Formats the negation of a flag, given its name.
    ///
    /// # Returns
    ///
    /// The test, if any.
    pub fn untaken(
        a: Option<Alternative>,
        not: impl Fn(&str) -> String,
    ) -> Option<String> {
        Self::ordered(a)
            .filter(|a| !a.first)
            .map(|a| not(&a.flag()))
    }

    /// Gives the statement, if any, that starts the alternative's
    /// branch: setting the flag, in each but the last.
    ///
    /// # Arguments
    ///
    /// * `a`   - Where the condition stands, if it is an alternative.
    /// * `set` - Formats setting a flag true, given its name.
    ///
    /// # Returns
    ///
    /// The statement, if any.
    pub fn take(
        a: Option<Alternative>,
        set: impl Fn(&str) -> String,
    ) -> Option<String> {
        Self::ordered(a).filter(|a| !a.last).map(|a| set(&a.flag()))
    }
}

/// Says where an item stands among alternatives whose criteria may hold
/// together.
///
/// # Arguments
///
/// * `items` - The items it is among.
/// * `i`     - Its place in them.
/// * `recs`  - The records of the model.
///
/// # Returns
///
/// Where it stands, or `None` if it isn't one of a group of such
/// alternatives of more than one, which needs no flag and is laid over
/// no other.
fn alternative(
    items: &[Item],
    i: usize,
    recs: &Records,
) -> Option<Alternative> {
    let group = |j: Option<usize>| match j.and_then(|j| items.get(j)) {
        Some(Item::Cond(c)) if c.choice != Choice::Exclusive => c.group,
        _ => 0,
    };
    let g = group(Some(i));
    if g == 0 {
        return None;
    }
    let first = group(i.checked_sub(1)) != g;
    let last = group(Some(i + 1)) != g;
    let overlay = match &items[i] {
        Item::Cond(c) if c.choice == Choice::Overlay => {
            Some(overlay_bytes(items, g, recs))
        }
        _ => None,
    };
    (!(first && last)).then_some(Alternative {
        group: g,
        first,
        last,
        overlay,
    })
}

/// How a decoder reads the items an include condition holds.
#[non_exhaustive]
#[derive(Debug, Clone)]
pub struct ReadCond<'m> {
    /// The values to declare before it, absent until it holds: each it
    /// holds, through the conditions and transforms inside it; none for a
    /// condition inside another, whose values the outermost declares.
    pub declare: Vec<&'m Local>,
    /// The checksum fields among `declare`, whose positions are declared
    /// before it too, absent until it holds (see [`guarded`]).
    pub positions: Vec<&'m Local>,
    /// The criteria, all of which must hold.
    pub criteria: &'m [Term],
    /// The items it holds.
    pub items: &'m [Item],
    /// Where it stands among ordered alternatives, if it is one.
    pub alternative: Option<Alternative>,
    /// For an include condition that compares an argument whose entry
    /// comes after it in the command, as `--resolve-open
    /// forward-condition:given-value` reads it (contradictory 79), the
    /// condition as written: the decoder, which hasn't read that argument
    /// yet, fails with Undecodable instead of testing the criteria, which
    /// it mustn't write, as they name a value not declared yet.
    pub undecodable: Option<String>,
}

/// Plans how a decoder reads an include condition.
///
/// # Arguments
///
/// * `recs`   - The records of the model.
/// * `c`      - The condition.
/// * `nested` - Whether it is inside another.
///
/// # Returns
///
/// The plan.
pub fn read_cond<'m>(
    recs: &'m Records,
    c: &'m Cond,
    nested: bool,
) -> ReadCond<'m> {
    let declare = cond_values(recs, c, nested);
    ReadCond {
        positions: checksums(&declare),
        declare,
        criteria: &c.criteria,
        items: &c.items,
        alternative: None,
        undecodable: c.forward.then(|| and_text(&c.criteria, recs)),
    }
}

/// Says whether encoding a value must first check that it is there: a
/// value in an include condition that its packet doesn't fix, whose
/// absence fails with Missing, whether it is written whole or in
/// segments.
///
/// # Arguments
///
/// * `n`     - The packet being encoded.
/// * `local` - The value.
/// * `recs`  - The records of the model.
///
/// # Returns
///
/// True if it must be checked.
pub fn must_be_present(
    n: &Node,
    local: &Shared<Local>,
    recs: &Records,
) -> bool {
    local.get(recs).optional && !n.fixed.contains_key(local)
}

/// Lists the values of a packet that keep their raw value beside the one
/// they hold, for a comparison with `useCalibratedValue` false: each has
/// a Local whose `raw` gives the raw value's type.
///
/// # Arguments
///
/// * `n`    - The packet.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// The values, in the packet's order.
pub fn kept_raws<'m>(n: &Shared<Node>, recs: &'m Records) -> Vec<&'m Local> {
    walk(&n.all_items(recs), true, recs)
        .into_iter()
        .filter_map(|it| match it {
            Item::Value(v) => Some(v.local.get(recs)),
            _ => None,
        })
        .filter(|l| l.raw.is_some() || !l.raw_members.is_empty())
        .collect()
}

/// Where a walk over a container's items stands.
#[derive(Debug, Clone, Copy)]
pub struct At<'a> {
    /// The indentation of the statements.
    pub depth: usize,
    /// The container's qualified name, for errors.
    pub where_: &'a str,
    /// Whether the items are inside an include condition.
    pub nested: bool,
}

impl<'a> At<'a> {
    /// Gives where the items of an include condition stand.
    ///
    /// # Returns
    ///
    /// One level deeper, nested.
    pub fn inside(&self) -> At<'a> {
        At {
            depth: self.depth + 1,
            nested: true,
            ..*self
        }
    }

    /// Gives where the entries of a copy of a repeated container stand:
    /// inside its loop, which is a scope of its own, as a container's
    /// entries are.
    ///
    /// # Arguments
    ///
    /// * `where_` - The repeated container's qualified name, for errors.
    /// * `levels` - How many levels deeper the loop's body is.
    ///
    /// # Returns
    ///
    /// Where they stand, not nested.
    pub fn copy(&self, where_: &'a str, levels: usize) -> At<'a> {
        At {
            depth: self.depth + levels,
            where_,
            nested: false,
        }
    }
}

/// What a generator writes for each item it decodes, in its language: the
/// walk over the items is [`walk_read`]'s.
pub trait ReadItems<'m>: sealed::Sealed {
    /// Moves the reader as a seek says.
    ///
    /// # Arguments
    ///
    /// * `at` - Where the walk stands.
    /// * `s`  - The seek.
    fn read_seek(&mut self, at: &At<'_>, s: &'m Seek);

    /// Notes where the reader is.
    ///
    /// # Arguments
    ///
    /// * `at` - Where the walk stands.
    /// * `id` - The mark's number.
    fn read_mark(&mut self, at: &At<'_>, id: i64);

    /// Reads past padding that must be zero.
    ///
    /// # Arguments
    ///
    /// * `at`   - Where the walk stands.
    /// * `bits` - The bits.
    fn read_pad(&mut self, at: &At<'_>, bits: i64);

    /// Moves the reader to where the packet's tail starts.
    ///
    /// # Arguments
    ///
    /// * `at` - Where the walk stands.
    /// * `t`  - The tail seek.
    fn read_tail_seek(&mut self, at: &At<'_>, t: &'m TailSeek);

    /// Reads past the packet's last bits.
    ///
    /// # Arguments
    ///
    /// * `at`   - Where the walk stands.
    /// * `bits` - The bits: a number, or what a value gives.
    fn read_tail_pad(&mut self, at: &At<'_>, bits: &'m Count);

    /// Reads past bits whose value is fixed, as many times as they are
    /// there.
    ///
    /// # Arguments
    ///
    /// * `at` - Where the walk stands.
    /// * `f`  - The fixed value.
    fn read_fixed(&mut self, at: &At<'_>, f: &'m Fixed);

    /// Checks criteria that must hold.
    ///
    /// # Arguments
    ///
    /// * `at` - Where the walk stands.
    /// * `r`  - The criteria.
    fn read_require(&mut self, at: &At<'_>, r: &'m Require);

    /// Checks a checksum.
    ///
    /// # Arguments
    ///
    /// * `at` - Where the walk stands.
    /// * `c`  - The check.
    fn read_verify(&mut self, at: &At<'_>, c: &'m Check);

    /// Reads past the rest of a container with a size.
    ///
    /// # Arguments
    ///
    /// * `at` - Where the walk stands.
    /// * `f`  - The fill.
    fn read_fill(&mut self, at: &At<'_>, f: &'m Fill);

    /// Reads one segment of a value read in segments.
    ///
    /// # Arguments
    ///
    /// * `at` - Where the walk stands.
    /// * `s`  - The segment.
    fn read_segment(&mut self, at: &At<'_>, s: &'m Segment);

    /// Reads a value.
    ///
    /// # Arguments
    ///
    /// * `at` - Where the walk stands.
    /// * `v`  - How.
    fn read_value(&mut self, at: &At<'_>, v: &ReadValue<'m>);

    /// Reads items that an include condition holds, when it holds: their
    /// own statements are [`walk_read`]'s, from `open_cond` to
    /// `close_cond`.
    ///
    /// # Arguments
    ///
    /// * `at` - Where the walk stands, outside the condition.
    /// * `c`  - How.
    fn open_cond(&mut self, at: &At<'_>, c: &ReadCond<'m>);

    /// Ends the items an include condition holds.
    ///
    /// # Arguments
    ///
    /// * `at` - Where the walk stands, outside the condition.
    /// * `c`  - How it was read.
    fn close_cond(&mut self, at: &At<'_>, c: &ReadCond<'m>);

    /// Reads items from what a transform makes of their bytes.
    ///
    /// # Arguments
    ///
    /// * `at` - Where the walk stands.
    /// * `t`  - The transform.
    fn read_transform(&mut self, at: &At<'_>, t: &'m Transform);

    /// Gives how many levels deeper than a list of copies of a repeated
    /// container the statements of one copy's entries are.
    ///
    /// # Returns
    ///
    /// The levels: two, the loop and a block of the copy's own, unless
    /// the language's loops are scopes of their own.
    fn copy_levels(&self) -> usize {
        2
    }

    /// Starts reading a list of copies of a repeated container: its
    /// storage, and the loop whose body reads one copy's entries, which
    /// are [`walk_read`]'s, at [`At::copy`].
    ///
    /// # Arguments
    ///
    /// * `at` - Where the walk stands.
    /// * `c`  - The list.
    fn open_copies(&mut self, at: &At<'_>, c: &Copies<'m>);

    /// Ends reading a list of copies of a repeated container: puts the
    /// copy whose entries were read in the list, and ends the loop.
    ///
    /// # Arguments
    ///
    /// * `at` - Where the walk stands, outside the loop.
    /// * `c`  - The list.
    fn close_copies(&mut self, at: &At<'_>, c: &Copies<'m>);
}

/// Writes the statements decoding items, each as the generator renders
/// it.
///
/// # Arguments
///
/// * `r`     - The generator.
/// * `recs`  - The records of the model.
/// * `items` - The items.
/// * `at`    - Where they stand.
///
/// # Panics
///
/// On an item that only compiling has, which a packet never holds.
pub fn walk_read<'m, R: ReadItems<'m>>(
    r: &mut R,
    recs: &'m Records,
    items: &'m [Item],
    at: &At<'_>,
) {
    for (i, it) in items.iter().enumerate() {
        match it {
            Item::Seek(s) => r.read_seek(at, s),
            Item::Mark(m) => r.read_mark(at, m.id),
            Item::Pad(p) => r.read_pad(at, p.bits),
            Item::TailSeek(t) => r.read_tail_seek(at, t),
            Item::Transform(t) => r.read_transform(at, t.get(recs)),
            Item::TailPad(p) => r.read_tail_pad(at, &p.bits),
            Item::Require(q) => r.read_require(at, q),
            Item::Verify(v) => r.read_verify(at, v.check.get(recs)),
            Item::Fill(f) => r.read_fill(at, f),
            Item::Segment(s) => r.read_segment(at, s.get(recs)),
            Item::Value(v) => match copies(recs, v, at.nested) {
                Some(c) => {
                    r.open_copies(at, &c);
                    let key = c.array.elem.key.as_str();
                    let inner = at.copy(key, r.copy_levels());
                    walk_read(r, recs, &c.body.items, &inner);
                    r.close_copies(at, &c);
                }
                None => r.read_value(at, &read_value(recs, v, at.nested)),
            },
            Item::Cond(c) => {
                let mut c = read_cond(recs, c, at.nested);
                c.alternative = alternative(items, i, recs);
                r.open_cond(at, &c);
                walk_read(r, recs, c.items, &at.inside());
                r.close_cond(at, &c);
            }
            Item::Fixed(f) => r.read_fixed(at, f),
            Item::EndSeek(_) | Item::NextSeek(_) => {
                panic!("an item that only compiling has")
            }
        }
    }
}

/// Where encoding takes a value from.
#[non_exhaustive]
#[derive(Debug, Clone, Copy)]
pub enum Source<'m> {
    /// The packet's field for it.
    Field {
        /// Whether the field is optional and must be there, failing with
        /// Missing if it isn't (see [`must_be_present`]).
        present: bool,
    },
    /// The size or count it works out from what the value sizes.
    Derived,
    /// What the packet fixes it at, as it is no field.
    Fixed(&'m Lit),
}

/// How an encoder writes a value, whole or in segments.
#[non_exhaustive]
#[derive(Debug, Clone)]
pub struct WriteSource<'m> {
    /// The value.
    pub local: &'m Shared<Local>,
    /// Where its value comes from.
    pub source: Source<'m>,
    /// Its type as written: a derived value's without its valid ranges
    /// (see [`written`]).
    pub vt: Arc<VType>,
}

/// Plans where encoding takes a value from.
///
/// # Arguments
///
/// * `n`     - The packet being encoded.
/// * `local` - The value.
/// * `recs`  - The records of the model.
///
/// # Returns
///
/// The plan.
pub fn write_source<'m>(
    n: &'m Node,
    local: &'m Shared<Local>,
    recs: &Records,
) -> WriteSource<'m> {
    let source = if let Some(v) = n.fixed.get(local) {
        Source::Fixed(v)
    } else if n.derived.contains_key(local) {
        Source::Derived
    } else {
        Source::Field {
            present: must_be_present(n, local, recs),
        }
    };
    WriteSource {
        local,
        source,
        vt: written(n, local, recs),
    }
}

/// How an encoder writes one value.
#[non_exhaustive]
#[derive(Debug, Clone)]
pub enum WriteValue<'m> {
    /// A checksum, which is worked out once the bits it covers are
    /// written: its place is noted and zeros written there.
    Computed {
        /// The checksum's field.
        local: &'m Local,
        /// Where its position is put.
        store: Store,
    },
    /// A value written from where it comes from.
    Whole(WriteSource<'m>),
}

/// How an encoder writes one segment of a value.
#[non_exhaustive]
#[derive(Debug, Clone)]
pub struct WriteSegment<'m> {
    /// The value.
    pub local: &'m Local,
    /// For its first segment: the whole value to encode first, and the
    /// bits of its encoding, which each segment takes its bits from.
    pub first: Option<(WriteSource<'m>, i64)>,
    /// The segment's bits.
    pub bits: i64,
    /// How far right of the value's encoding the segment's bits are.
    pub shift: i64,
}

/// How an encoder writes the items an include condition holds.
#[non_exhaustive]
#[derive(Debug, Clone)]
pub struct WriteCond<'m> {
    /// The checksum fields it holds that encoding computes (not those of
    /// `check-encode:caller-value`), through the conditions and
    /// transforms inside it, whose positions are declared before it,
    /// absent until it holds (see [`guarded`]); none for a condition
    /// inside another, whose outermost declares them.
    pub positions: Vec<&'m Local>,
    /// The criteria, all of which must hold.
    pub criteria: &'m [Term],
    /// Where it stands among ordered alternatives, if it is one.
    pub alternative: Option<Alternative>,
    /// For an entry's include condition, the fields inside it, through
    /// the conditions and transforms inside it, whose values the program
    /// gives: under `--resolve-open
    /// excluded-value:runtime-error` (undefined 97), encoding fails with
    /// Excluded if one has a value when the condition doesn't hold. None
    /// for a condition that is no entry's include condition.
    pub excluded: Vec<Shared<Local>>,
    /// Why the entry is left out, as written for that error.
    pub text: String,
    /// For an alternative of an IndirectParameterRefEntry or of the
    /// containers derived from an included abstract one, where it stands
    /// in its group, for the check that no value given is left out.
    pub choice: Option<ChoiceArm>,
}

/// Where an alternative of an IndirectParameterRefEntry or of the
/// containers derived from an included abstract one stands in its group:
/// under `--resolve-open excluded-value:runtime-error` (undefined 97),
/// the encoder notes which alternatives are taken, and after the last
/// fails with Excluded if a value given is left out.
#[non_exhaustive]
#[derive(Debug, Clone)]
pub struct ChoiceArm {
    /// The group's id, which names what notes the alternatives taken.
    pub group: i64,
    /// Its place in the group, from 0.
    pub index: usize,
    /// How many alternatives the group has.
    pub count: usize,
    /// Whether the group leaves out a value the program may give, so
    /// that the alternatives taken are noted and checked.
    pub checked: bool,
    /// On the group's last alternative, what is checked after it; `None`
    /// on the others, and where nothing is.
    pub check: Option<ChoiceCheck>,
}

impl ChoiceArm {
    /// Gives the name of what notes the alternatives taken.
    ///
    /// # Returns
    ///
    /// The name.
    pub fn taken(&self) -> String {
        format!("taken{}", self.group)
    }

    /// Gives the name of why a value the group leaves out is left out.
    ///
    /// # Returns
    ///
    /// The name.
    pub fn why(&self) -> String {
        format!("why{}", self.group)
    }
}

/// What is checked after a group of alternatives: see [`ChoiceArm`].
#[non_exhaustive]
#[derive(Debug, Clone)]
pub struct ChoiceCheck {
    /// Why a value is left out, for the error, when each alternative is
    /// the first taken, in order, then when none is.
    pub reasons: Vec<String>,
    /// Each value the program may give that the group leaves out unless
    /// one of the alternatives holding it is taken, in the packet's
    /// order, and those alternatives' places.
    pub values: Vec<(Shared<Local>, Vec<usize>)>,
}

/// Says whether encoding takes a value from the program, one it may
/// give or leave absent: a field that may be absent, other than a
/// checksum field and a value the packet fixes or works out.
///
/// # Arguments
///
/// * `n`    - The packet being encoded.
/// * `l`    - The value.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// Whether it does.
fn given(n: &Node, l: &Shared<Local>, recs: &Records) -> bool {
    !l.get(recs).computed()
        && !n.derived.contains_key(l)
        && must_be_present(n, l, recs)
}

/// Counts the entries of a value among some items, through their
/// conditions and transforms and the copies of repeated containers.
///
/// # Arguments
///
/// * `items` - The items.
/// * `l`     - The value.
/// * `recs`  - The records of the model.
///
/// # Returns
///
/// How many there are.
fn count_value(items: &[Item], l: &Shared<Local>, recs: &Records) -> usize {
    walk_copies(items, recs)
        .iter()
        .filter(|it| matches!(it, Item::Value(v) if v.local == *l))
        .count()
}

/// Says where a Cond stands among the alternatives of an
/// IndirectParameterRefEntry or of the containers derived from an
/// included abstract one, and on the last what is checked after them.
///
/// # Arguments
///
/// * `n`     - The packet being encoded.
/// * `items` - The items the Cond is among.
/// * `i`     - Its place in them.
/// * `recs`  - The records of the model.
///
/// # Returns
///
/// Where it stands, or `None` if it isn't one of such a group.
fn choice_arm(
    n: &Node,
    items: &[Item],
    i: usize,
    recs: &Records,
) -> Option<ChoiceArm> {
    let group = |it: &Item| match it {
        Item::Cond(c) => c.group,
        _ => 0,
    };
    let g = group(&items[i]);
    if g == 0 {
        return None;
    }
    let mut start = i;
    while start > 0 && group(&items[start - 1]) == g {
        start -= 1;
    }
    let end = i + items[i..].iter().take_while(|it| group(it) == g).count();
    let arms: Vec<&Cond> = items[start..end]
        .iter()
        .filter_map(|it| match it {
            Item::Cond(c) => Some(c),
            _ => None,
        })
        .collect();
    // Every entry of the packet, to find a value written outside the
    // group too.
    let mut whole: Vec<Item> = n.own_items.clone();
    let mut at = Some(n);
    while let Some(m) = at {
        whole.extend(m.items.iter().cloned());
        at = m.base.as_ref().map(|b| b.get(recs));
    }
    let inside: Vec<Item> = items[start..end].to_vec();
    let mut values: Vec<(Shared<Local>, Vec<usize>)> = Vec::new();
    for a in &arms {
        for it in walk_copies(&a.items, recs) {
            let Item::Value(v) = it else { continue };
            let l = v.local;
            if !given(n, &l, recs) || values.iter().any(|e| e.0 == l) {
                continue;
            }
            // One written outside the group is never left out.
            if count_value(&whole, &l, recs) > count_value(&inside, &l, recs) {
                continue;
            }
            let holding: Vec<usize> = arms
                .iter()
                .enumerate()
                .filter(|(_, b)| count_value(&b.items, &l, recs) > 0)
                .map(|(k, _)| k)
                .collect();
            values.push((l, holding));
        }
    }
    let last = i + 1 == end;
    let check = (last && !values.is_empty()).then(|| ChoiceCheck {
        reasons: arms
            .iter()
            .map(|c| c.chosen_reason(recs))
            .chain(arms[0].none_reason())
            .collect(),
        values: values.clone(),
    });
    Some(ChoiceArm {
        group: g,
        index: i - start,
        count: arms.len(),
        checked: !values.is_empty(),
        check,
    })
}

/// Lists the fields inside an entry's include condition whose values the
/// program gives: those that may be absent, other than checksum fields
/// and values the packet fixes or works out.
///
/// # Arguments
///
/// * `n`    - The packet being encoded.
/// * `c`    - The condition.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// The fields, in the packet's order; none unless the condition is an
/// entry's include condition, rather than one of a group of
/// alternatives.
fn excluded(n: &Node, c: &Cond, recs: &Records) -> Vec<Shared<Local>> {
    let mut out: Vec<Shared<Local>> = Vec::new();
    if c.group != 0 {
        return out;
    }
    for it in walk(&c.items, true, recs) {
        let Item::Value(v) = it else { continue };
        if given(n, &v.local, recs) && !out.contains(&v.local) {
            out.push(v.local);
        }
    }
    out
}

/// What a generator writes for each item it encodes, in its language: the
/// walk over the items is [`walk_write`]'s.
pub trait WriteItems<'m>: sealed::Sealed {
    /// Moves the writer as a seek says.
    ///
    /// # Arguments
    ///
    /// * `at` - Where the walk stands.
    /// * `s`  - The seek.
    fn write_seek(&mut self, at: &At<'_>, s: &'m Seek);

    /// Notes where the writer is.
    ///
    /// # Arguments
    ///
    /// * `at` - Where the walk stands.
    /// * `id` - The mark's number.
    fn write_mark(&mut self, at: &At<'_>, id: i64);

    /// Writes bits whose value is fixed, as many times as they are there.
    ///
    /// # Arguments
    ///
    /// * `at` - Where the walk stands.
    /// * `f`  - The fixed value.
    fn write_fixed(&mut self, at: &At<'_>, f: &'m Fixed);

    /// Writes zeros: padding, or the packet's last bits.
    ///
    /// # Arguments
    ///
    /// * `at`   - Where the walk stands.
    /// * `bits` - The bits.
    fn write_zeros(&mut self, at: &At<'_>, bits: i64);

    /// Moves the writer to where the packet's tail starts.
    ///
    /// # Arguments
    ///
    /// * `at` - Where the walk stands.
    /// * `t`  - The tail seek.
    fn write_tail_seek(&mut self, at: &At<'_>, t: &'m TailSeek);

    /// Writes the zeros that end the packet after an entry placed by a
    /// TailSeek.
    ///
    /// # Arguments
    ///
    /// * `at`   - Where the walk stands.
    /// * `bits` - The bits: a number, or what a value gives.
    fn write_tail_pad(&mut self, at: &At<'_>, bits: &'m Count);

    /// Checks criteria that must hold.
    ///
    /// # Arguments
    ///
    /// * `at` - Where the walk stands.
    /// * `r`  - The criteria.
    fn write_require(&mut self, at: &At<'_>, r: &'m Require);

    /// Works out a checksum and writes it into its field.
    ///
    /// # Arguments
    ///
    /// * `at`    - Where the walk stands.
    /// * `c`     - The check.
    /// * `early` - Whether it is inside a transform, before what the
    ///             transform makes of the bits.
    fn write_patch(&mut self, at: &At<'_>, c: &'m Check, early: bool);

    /// Writes zeros to the end of a container with a size.
    ///
    /// # Arguments
    ///
    /// * `at` - Where the walk stands.
    /// * `f`  - The fill.
    fn write_fill(&mut self, at: &At<'_>, f: &'m Fill);

    /// Writes one segment of a value.
    ///
    /// # Arguments
    ///
    /// * `at` - Where the walk stands.
    /// * `s`  - How.
    fn write_segment(&mut self, at: &At<'_>, s: &WriteSegment<'m>);

    /// Writes a value.
    ///
    /// # Arguments
    ///
    /// * `at` - Where the walk stands.
    /// * `v`  - How.
    fn write_value(&mut self, at: &At<'_>, v: &WriteValue<'m>);

    /// Starts the items an include condition holds, written when it holds.
    ///
    /// # Arguments
    ///
    /// * `at` - Where the walk stands, outside the condition.
    /// * `c`  - How.
    fn open_write_cond(&mut self, at: &At<'_>, c: &WriteCond<'m>);

    /// Ends the items an include condition holds.
    ///
    /// # Arguments
    ///
    /// * `at` - Where the walk stands, outside the condition.
    /// * `c`  - How it was written.
    fn close_write_cond(&mut self, at: &At<'_>, c: &WriteCond<'m>);

    /// Notes where the bytes a transform is given start.
    ///
    /// # Arguments
    ///
    /// * `at` - Where the walk stands.
    /// * `t`  - The transform.
    fn open_transform(&mut self, at: &At<'_>, t: &'m Transform);

    /// Copies out the bytes a transform is given, for the checks of what
    /// follows it.
    ///
    /// # Arguments
    ///
    /// * `at` - Where the walk stands.
    /// * `t`  - The transform.
    fn keep_transformed(&mut self, at: &At<'_>, t: &'m Transform);

    /// Replaces the bytes a transform is given with what it makes of them.
    ///
    /// # Arguments
    ///
    /// * `at` - Where the walk stands.
    /// * `t`  - The transform.
    fn close_transform(&mut self, at: &At<'_>, t: &'m Transform);

    /// Gives how many levels deeper than a list of copies of a repeated
    /// container the statements writing one copy's entries are.
    ///
    /// # Returns
    ///
    /// The levels: two, a block and the loop, unless the language's
    /// loops need no block around them.
    fn copy_levels(&self) -> usize {
        2
    }

    /// Starts writing a list of copies of a repeated container: checks
    /// its count, and starts the loop whose body writes one copy's
    /// entries, which are [`walk_write`]'s, at [`At::copy`], each taking
    /// its value from the copy.
    ///
    /// # Arguments
    ///
    /// * `at` - Where the walk stands.
    /// * `c`  - The list.
    fn open_write_copies(&mut self, at: &At<'_>, c: &WriteCopies<'m>);

    /// Ends writing a list of copies of a repeated container.
    ///
    /// # Arguments
    ///
    /// * `at` - Where the walk stands, outside the loop.
    /// * `c`  - The list.
    fn close_write_copies(&mut self, at: &At<'_>, c: &WriteCopies<'m>);
}

/// How an encoder writes a list of copies of a repeated container.
#[non_exhaustive]
#[derive(Debug, Clone)]
pub struct WriteCopies<'m> {
    /// The list and how it is encoded.
    pub copies: Copies<'m>,
    /// Where the list comes from.
    pub source: WriteSource<'m>,
    /// Where in a copy each of its entries' values is.
    pub entries: Vec<CopyEntry<'m>>,
}

/// One of the values of a copy of a repeated container's entries, and
/// the member of the copy holding it.
#[non_exhaustive]
#[derive(Debug, Clone)]
pub struct CopyEntry<'m> {
    /// The value.
    pub local: Shared<Local>,
    /// The members leading from the copy to the one holding it; the last
    /// may be one the copy is fixed at, which holds no field.
    pub path: Vec<&'m Member>,
}

/// Lists where in a copy of a repeated container each of its entries'
/// values is.
///
/// # Arguments
///
/// * `vt`     - The copy's aggregate type.
/// * `fields` - Where each of its members is among the values.
///
/// # Returns
///
/// The values, each with the members leading to it.
pub fn copy_entries<'m>(
    vt: &'m VType,
    fields: &'m [CopyField],
) -> Vec<CopyEntry<'m>> {
    let mut out = Vec::new();
    add_entries(vt, fields, &mut Vec::new(), &mut out);
    out
}

/// Adds the values of a copy's members to a list, as [`copy_entries`]
/// gives them.
///
/// # Arguments
///
/// * `vt`     - The aggregate type holding the members.
/// * `fields` - Where each of its members is among the values.
/// * `path`   - The members leading to the aggregate.
/// * `out`    - The list.
fn add_entries<'m>(
    vt: &'m VType,
    fields: &'m [CopyField],
    path: &mut Vec<&'m Member>,
    out: &mut Vec<CopyEntry<'m>>,
) {
    let Encoding::Aggregate(a) = &vt.enc else {
        unreachable!("a copy is an aggregate")
    };
    for (m, f) in a.members.iter().zip(fields) {
        path.push(m);
        match f {
            CopyField::Value(lc) => out.push(CopyEntry {
                local: *lc,
                path: path.clone(),
            }),
            CopyField::Members(fs) => add_entries(&m.vtype, fs, path, out),
        }
        path.pop();
    }
}

/// Writes the statements encoding items, each as the generator renders
/// it.
///
/// # Arguments
///
/// * `w`     - The generator.
/// * `n`     - The packet being encoded.
/// * `recs`  - The records of the model.
/// * `items` - The items.
/// * `at`    - Where they stand.
///
/// # Panics
///
/// On an item that only compiling has, which a packet never holds.
pub fn walk_write<'m, W: WriteItems<'m>>(
    w: &mut W,
    n: &'m Node,
    recs: &'m Records,
    items: &'m [Item],
    at: &At<'_>,
) {
    for (i, it) in items.iter().enumerate() {
        match it {
            Item::Seek(s) => w.write_seek(at, s),
            Item::Mark(m) => w.write_mark(at, m.id),
            Item::Fixed(f) => w.write_fixed(at, f),
            Item::Pad(p) => w.write_zeros(at, p.bits),
            Item::TailPad(p) => w.write_tail_pad(at, &p.bits),
            Item::TailSeek(t) => w.write_tail_seek(at, t),
            Item::Transform(t) => {
                // Its items, then what the transform makes of them.
                let t = t.get(recs);
                w.open_transform(at, t);
                walk_write(w, n, recs, &t.items, at);
                for c in &t.patches {
                    w.write_patch(at, c.get(recs), true);
                }
                if t.keeps {
                    w.keep_transformed(at, t);
                }
                w.close_transform(at, t);
            }
            Item::Require(r) => w.write_require(at, r),
            Item::Verify(v) => w.write_patch(at, v.check.get(recs), false),
            Item::Fill(f) => w.write_fill(at, f),
            Item::Cond(c) => {
                let wc = WriteCond {
                    positions: checksums(&cond_values(recs, c, at.nested))
                        .into_iter()
                        .filter(|l| l.computed())
                        .collect(),
                    criteria: &c.criteria,
                    alternative: alternative(items, i, recs),
                    excluded: excluded(n, c, recs),
                    text: c.chosen_reason(recs),
                    choice: choice_arm(n, items, i, recs),
                };
                w.open_write_cond(at, &wc);
                walk_write(w, n, recs, &c.items, &at.inside());
                w.close_write_cond(at, &wc);
            }
            // A checksum field's segment: zeros, which its check fills in
            // at the Mark before it.
            Item::Segment(s) if s.get(recs).local.get(recs).computed() => {
                w.write_zeros(at, s.get(recs).bits)
            }
            Item::Segment(s) => {
                let s = s.get(recs);
                let first =
                    s.first.then(|| (write_source(n, &s.local, recs), s.total));
                w.write_segment(
                    at,
                    &WriteSegment {
                        local: s.local.get(recs),
                        first,
                        bits: s.bits,
                        shift: s.shift,
                    },
                );
            }
            // Written by its segments.
            Item::Value(v) if v.assembled != 0 => {}
            Item::Value(v) if copies(recs, v, at.nested).is_some() => {
                let c = copies(recs, v, at.nested).expect("copies");
                let wc = WriteCopies {
                    copies: c,
                    source: write_source(n, &v.local, recs),
                    entries: copy_entries(&c.array.elem, &c.body.fields),
                };
                w.open_write_copies(at, &wc);
                let key = c.array.elem.key.as_str();
                let inner = at.copy(key, w.copy_levels());
                walk_write(w, n, recs, &c.body.items, &inner);
                w.close_write_copies(at, &wc);
            }
            Item::Value(v) => {
                let lc = v.local.get(recs);
                let plan = if lc.computed() {
                    WriteValue::Computed {
                        local: lc,
                        store: store(at.nested),
                    }
                } else {
                    WriteValue::Whole(write_source(n, &v.local, recs))
                };
                w.write_value(at, &plan);
            }
            Item::EndSeek(_) | Item::NextSeek(_) => {
                panic!("an item that only compiling has")
            }
        }
    }
}

impl sealed::Sealed for super::rust::RustEmitter<'_> {}
impl sealed::Sealed for super::rust::RustWrite<'_, '_> {}
impl sealed::Sealed for super::python::PythonEmitter<'_> {}
impl sealed::Sealed for super::python::PythonWrite<'_, '_> {}
impl sealed::Sealed for super::c::CEmitter<'_> {}
impl sealed::Sealed for super::c::CWrite<'_, '_> {}

/// Where reading or writing a value stands among the members and
/// elements whose raw values it keeps ([`Local::raw_members`]): which of
/// their paths still lead from here, and how many of their steps have
/// been taken.
#[derive(Debug, Clone, Copy)]
pub struct KeepAt {
    /// Bit `n` is set while the path of raw member `n` leads from here.
    pub mask: u64,
    /// The steps of those paths taken so far.
    pub at: usize,
}

impl KeepAt {
    /// Gives where reading or writing a value starts.
    ///
    /// # Arguments
    ///
    /// * `l` - The value's Local.
    ///
    /// # Returns
    ///
    /// Every path leading from the value, or `None` if it keeps no
    /// member's or element's raw value.
    pub fn all(l: &Local) -> Option<Self> {
        let n = l.raw_members.len();
        (n > 0).then(|| KeepAt {
            mask: if n == 64 { u64::MAX } else { (1 << n) - 1 },
            at: 0,
        })
    }

    /// Gives the paths still leading from here, by number.
    ///
    /// # Arguments
    ///
    /// * `l` - The value's Local.
    ///
    /// # Returns
    ///
    /// Each path's number and its steps.
    fn paths(self, l: &Local) -> impl Iterator<Item = (usize, &[PathStep])> {
        l.raw_members
            .iter()
            .enumerate()
            .filter(move |(n, _)| self.mask & (1 << n) != 0)
            .map(|(n, (p, _))| (n, p.as_slice()))
    }

    /// Steps into a member of the aggregate read or written here.
    ///
    /// # Arguments
    ///
    /// * `l`     - The value's Local.
    /// * `ident` - The member's field name.
    ///
    /// # Returns
    ///
    /// Where the member's reading or writing stands, or `None` if no path
    /// leads into it.
    pub fn member(self, l: &Local, ident: &str) -> Option<Self> {
        let mut mask = 0;
        for (n, p) in self.paths(l) {
            if matches!(p.get(self.at), Some(PathStep::Field(f)) if f == ident)
            {
                mask |= 1 << n;
            }
        }
        (mask != 0).then_some(KeepAt {
            mask,
            at: self.at + 1,
        })
    }

    /// Steps into the elements of the array read or written here.
    ///
    /// # Arguments
    ///
    /// * `l` - The value's Local.
    ///
    /// # Returns
    ///
    /// Each element a path leads into, once, and where its reading or
    /// writing stands.
    pub fn elements(self, l: &Local) -> Vec<(&Index, KeepAt)> {
        let mut out: Vec<(&Index, KeepAt)> = Vec::new();
        for (n, p) in self.paths(l) {
            let Some(PathStep::Index(ix)) = p.get(self.at) else {
                continue;
            };
            match out.iter_mut().find(|(i, _)| *i == ix) {
                Some((_, k)) => k.mask |= 1 << n,
                None => out.push((
                    ix,
                    KeepAt {
                        mask: 1 << n,
                        at: self.at + 1,
                    },
                )),
            }
        }
        out
    }

    /// Gives the member or element whose raw value the scalar read or
    /// written here is.
    ///
    /// # Arguments
    ///
    /// * `l` - The value's Local.
    ///
    /// # Returns
    ///
    /// Its number in [`Local::raw_members`], if a path ends here.
    pub fn leaf(self, l: &Local) -> Option<usize> {
        self.paths(l)
            .find(|(_, p)| p.len() == self.at)
            .map(|(n, _)| n)
    }
}

/// Gives the condition that the element an array's loop reads or writes
/// is one a path leads into.
///
/// # Arguments
///
/// * `ix`  - The element's index.
/// * `i`   - The expression for the loop's index.
/// * `n`   - The expression for the array's elements.
/// * `div` - The language's integer division operator.
///
/// # Returns
///
/// The condition, in the syntax Rust, C and Python share.
pub fn element_is(ix: &Index, i: &str, n: &str, div: &str) -> String {
    if ix.stride != 0 {
        // An element of an array whose count varies, in a dimension of a
        // fixed size: at `i + stride * d`, `d` the length over `per`.
        format!("{i} == {} + {} * ({n} {div} {})", ix.i, ix.stride, ix.per)
    } else {
        format!("{i} == {}", ix.i)
    }
}

/// Says whether a path into a value may reach an element that isn't
/// there: one of an array whose count another value gives.
///
/// # Arguments
///
/// * `path` - The path.
///
/// # Returns
///
/// Whether it may.
pub fn may_be_missing(path: &[PathStep]) -> bool {
    path.iter().any(|p| {
        matches!(p, PathStep::Index(ix) if ix.count.is_none() || ix.stride != 0)
    })
}

/// What a generator writes, in its own syntax, for the decoder to pick
/// the packet among the containers or meta-commands derived from one, as
/// `--resolve-open derived-match` and `forward-condition` read it. The
/// provided methods decide what is written, once for every generator: a
/// derived node is tried with its reader's state saved, where its
/// criteria compare its own entries (`forward-condition:decode-then-test`)
/// or the deepest one is searched for (`derived-match:most-derived`), and
/// the state put back where it isn't taken; nothing is allocated to try
/// one.
pub trait Dispatch<'m>: sealed::Sealed {
    /// Gives the compiled mission.
    ///
    /// # Returns
    ///
    /// The mission.
    fn mission(&self) -> &'m Mission;

    /// Writes what a derived node's criteria need before they are tested,
    /// and gives the test.
    ///
    /// # Arguments
    ///
    /// * `c`     - The derived node.
    /// * `depth` - The indentation of the statements.
    ///
    /// # Returns
    ///
    /// The expression that its criteria hold.
    fn criteria_test(&mut self, c: &Shared<Node>, depth: usize) -> String;

    /// Writes the reading of a derived node's own entries, the hooks they
    /// call checked first.
    ///
    /// # Arguments
    ///
    /// * `c`     - The derived node.
    /// * `depth` - The indentation of the statements.
    fn read_derived(&mut self, c: &Shared<Node>, depth: usize);

    /// Writes what a concrete node's own_criteria need before they are
    /// tested, and gives the test, for trying it as the packet.
    ///
    /// # Arguments
    ///
    /// * `c`     - The node.
    /// * `depth` - The indentation of the statements.
    ///
    /// # Returns
    ///
    /// The expression that they hold, or `None` for a node without any.
    fn own_test(&mut self, c: &Shared<Node>, depth: usize) -> Option<String>;

    /// Writes the start of statements run only when a test holds.
    ///
    /// # Arguments
    ///
    /// * `test`  - The test.
    /// * `depth` - The indentation of the statement; the statements run
    ///             are one deeper.
    fn open_if(&mut self, test: &str, depth: usize);

    /// Writes the start of a block whose declarations end with it.
    ///
    /// # Arguments
    ///
    /// * `depth` - The indentation of the statement.
    ///
    /// # Returns
    ///
    /// The indentation of the statements in the block.
    fn open_scope(&mut self, depth: usize) -> usize;

    /// Writes the end of what [`Dispatch::open_if`] or
    /// [`Dispatch::open_scope`] started, if the language marks it.
    ///
    /// # Arguments
    ///
    /// * `depth` - The indentation of the statement that started it.
    fn close(&mut self, depth: usize);

    /// Writes keeping the reader's state, to put it back later.
    ///
    /// # Arguments
    ///
    /// * `name`  - The name it is kept under.
    /// * `depth` - The indentation of the statement.
    fn save(&mut self, name: &str, depth: usize);

    /// Writes putting back the reader's state kept by
    /// [`Dispatch::save`].
    ///
    /// # Arguments
    ///
    /// * `name`  - The name it was kept under.
    /// * `depth` - The indentation of the statement.
    fn restore(&mut self, name: &str, depth: usize);

    /// Writes the declaration of a flag set later, in a block inside.
    ///
    /// # Arguments
    ///
    /// * `name`  - The flag's name.
    /// * `depth` - The indentation of the statement.
    fn declare_flag(&mut self, name: &str, depth: usize);

    /// Writes setting a flag, or declaring it set.
    ///
    /// # Arguments
    ///
    /// * `name`    - The flag's name.
    /// * `test`    - The expression it is set to.
    /// * `declare` - Whether it is declared here, rather than by
    ///               [`Dispatch::declare_flag`] before.
    /// * `depth`   - The indentation of the statement.
    fn set_flag(&mut self, name: &str, test: &str, declare: bool, depth: usize);

    /// Writes failing with Ambiguous where more than one flag is set.
    ///
    /// # Arguments
    ///
    /// * `n`     - The node whose derived nodes the flags are of.
    /// * `flags` - The flags' names.
    /// * `depth` - The indentation of the statement.
    fn ambiguous_if_many(&mut self, n: &Node, flags: &[String], depth: usize);

    /// Writes the declarations of what `derived-match:most-derived` keeps
    /// while it searches below a node: the number of the deepest
    /// candidate found (0 for none), its level, and whether another as
    /// deep was found.
    ///
    /// # Arguments
    ///
    /// * `n`     - The node's index, which names them.
    /// * `depth` - The indentation of the statements.
    fn declare_best(&mut self, n: usize, depth: usize);

    /// Writes taking a candidate as the deepest if it is deeper than the
    /// deepest found so far, and noting a tie if it is as deep.
    ///
    /// # Arguments
    ///
    /// * `n`     - The index of the node searched below.
    /// * `level` - How many derivations below that node it is.
    /// * `id`    - Its number, as [`super::common::candidates`] gives it.
    /// * `depth` - The indentation of the statements.
    fn note_best(&mut self, n: usize, level: usize, id: usize, depth: usize);

    /// Writes failing with Ambiguous where the deepest two candidates
    /// found below a node are as deep.
    ///
    /// # Arguments
    ///
    /// * `n`     - The node searched below.
    /// * `index` - Its index.
    /// * `depth` - The indentation of the statements.
    fn ambiguous_if_tie(&mut self, n: &Node, index: usize, depth: usize);

    /// Gives the test that the deepest candidate found below a node is
    /// one of some.
    ///
    /// # Arguments
    ///
    /// * `n`   - The index of the node searched below.
    /// * `ids` - The candidates' numbers.
    ///
    /// # Returns
    ///
    /// The test.
    fn best_in(&self, n: usize, ids: &[usize]) -> String;

    /// Writes what decoding does once no node derived from one is the
    /// packet: an abstract node fails with NoMatch, and a concrete one is
    /// checked and returned as the packet.
    ///
    /// # Arguments
    ///
    /// * `ns`    - The node.
    /// * `depth` - The indentation of the statements.
    fn own(&mut self, ns: &Shared<Node>, depth: usize);

    /// Writes reading a derived node's own entries while it is tried, as
    /// [`TRIAL_ERROR`] says an error reading them is taken: the
    /// generators write [`TrialError::FailsPacket`], the error failing
    /// the packet, alone.
    ///
    /// # Arguments
    ///
    /// * `c`     - The derived node.
    /// * `depth` - The indentation of the statements.
    ///
    /// # Panics
    ///
    /// If [`TRIAL_ERROR`] is [`TrialError::CountsAsNoMatch`], which the
    /// generators don't write yet.
    fn read_trial(&mut self, c: &Shared<Node>, depth: usize) {
        match TRIAL_ERROR {
            TrialError::FailsPacket => self.read_derived(c, depth),
            TrialError::CountsAsNoMatch => panic!(
                "the generators don't yet write a candidate whose entries \
                 fail to decode as not matching"
            ),
        }
    }

    /// Writes the statements that, after a node's entries are read, read
    /// those of the packet derived from it, recursively, as
    /// `--resolve-open derived-match` reads it, and return it.
    ///
    /// # Arguments
    ///
    /// * `ns`    - The node whose entries were just read.
    /// * `depth` - The indentation of the statements.
    fn dispatch(&mut self, ns: &Shared<Node>, depth: usize) {
        let m = self.mission();
        if derived_pick(m) != DerivedPick::MostDerived {
            self.first(ns, false, depth);
            return;
        }
        let found = contenders(m, ns);
        if found.is_empty() {
            self.first(ns, true, depth);
            return;
        }
        let n = ns.index();
        self.declare_best(n, depth);
        for c in &found {
            self.probe(n, c, 1, depth);
        }
        self.ambiguous_if_tie(ns.get(&m.recs), n, depth);
        self.path(n, ns, depth);
    }

    /// Writes the statements that try the nodes derived from one in
    /// document order and take the first whose criteria hold, failing
    /// first with Ambiguous where those of more than one hold under
    /// `--resolve-open derived-match:runtime-error`; with none, the node
    /// is the packet, or fails with NoMatch if it is abstract.
    ///
    /// # Arguments
    ///
    /// * `ns`       - The node whose entries were just read.
    /// * `messages` - Whether its Messages alone are tried, as
    ///                `derived-match:most-derived` does once it has picked
    ///                the node.
    /// * `depth`    - The indentation of the statements.
    fn first(&mut self, ns: &Shared<Node>, messages: bool, depth: usize) {
        let m = self.mission();
        let recs = &m.recs;
        let n = ns.get(recs);
        // The tests of those whose criteria are tested together first.
        let counted = if messages { Vec::new() } else { counted(m, n) };
        let mut flags: Vec<(usize, String)> = Vec::new();
        for cs in &counted {
            let name = format!("matched{}", cs.index());
            if cs.get(recs).criteria_after {
                self.declare_flag(&name, depth);
                let inner = self.open_scope(depth);
                let s = format!("s{}", cs.index());
                self.save(&s, inner);
                self.read_trial(cs, inner);
                let t = self.criteria_test(cs, inner);
                self.set_flag(&name, &t, false, inner);
                self.restore(&s, inner);
                self.close(depth);
            } else {
                let t = self.criteria_test(cs, depth);
                self.set_flag(&name, &t, true, depth);
            }
            flags.push((cs.index(), name));
        }
        if !flags.is_empty() {
            let names: Vec<String> =
                flags.iter().map(|f| f.1.clone()).collect();
            self.ambiguous_if_many(n, &names, depth);
        }
        for cs in &n.children {
            let c = cs.get(recs);
            if !tried(c) || (messages && !c.message) {
                continue;
            }
            if let Some((_, flag)) = flags.iter().find(|f| f.0 == cs.index()) {
                self.open_if(flag, depth);
                self.read_derived(cs, depth + 1);
                self.dispatch(cs, depth + 1);
                self.close(depth);
            } else if c.criteria_after {
                // Its entries first, then its criteria.
                let inner = self.open_scope(depth);
                let s = format!("s{}", cs.index());
                self.save(&s, inner);
                self.read_trial(cs, inner);
                let t = self.criteria_test(cs, inner);
                self.open_if(&t, inner);
                self.dispatch(cs, inner + 1);
                self.close(inner);
                self.restore(&s, inner);
                self.close(depth);
            } else {
                let t = self.criteria_test(cs, depth);
                self.open_if(&t, depth);
                self.read_derived(cs, depth + 1);
                self.dispatch(cs, depth + 1);
                self.close(depth);
            }
        }
        self.own(ns, depth);
    }

    /// Writes the statements that try a node below the one decoded, under
    /// `--resolve-open derived-match:most-derived`, and those below it in
    /// turn: its entries read and its criteria tested, it noted as the
    /// deepest candidate where it is one, and the reader's state put back
    /// after.
    ///
    /// # Arguments
    ///
    /// * `root`  - The index of the node decoded.
    /// * `cs`    - The node tried.
    /// * `level` - How many derivations below the node decoded it is.
    /// * `depth` - The indentation of the statements.
    fn probe(
        &mut self,
        root: usize,
        cs: &Shared<Node>,
        level: usize,
        depth: usize,
    ) {
        let m = self.mission();
        let c = cs.get(&m.recs);
        let inner = self.open_scope(depth);
        let s = format!("s{}", cs.index());
        self.save(&s, inner);
        if c.criteria_after {
            self.read_trial(cs, inner);
            let t = self.criteria_test(cs, inner);
            self.open_if(&t, inner);
        } else {
            let t = self.criteria_test(cs, inner);
            self.open_if(&t, inner);
            self.read_trial(cs, inner + 1);
        }
        let body = inner + 1;
        if !c.abstract_ {
            match self.own_test(cs, body) {
                Some(t) => {
                    self.open_if(&t, body);
                    self.note_best(root, level, cs.index() + 1, body + 1);
                    self.close(body);
                }
                None => self.note_best(root, level, cs.index() + 1, body),
            }
        }
        for g in contenders(m, cs) {
            self.probe(root, &g, level + 1, body);
        }
        self.close(inner);
        self.restore(&s, inner);
        self.close(depth);
    }

    /// Writes the statements that, under `--resolve-open
    /// derived-match:most-derived`, read the entries of the nodes on the
    /// way to the deepest candidate found, and return it.
    ///
    /// # Arguments
    ///
    /// * `root`  - The index of the node decoded.
    /// * `at`    - The node whose entries were just read on the way.
    /// * `depth` - The indentation of the statements.
    fn path(&mut self, root: usize, at: &Shared<Node>, depth: usize) {
        let m = self.mission();
        for c in contenders(m, at) {
            let t = self.best_in(root, &candidates(m, &c));
            self.open_if(&t, depth);
            self.read_derived(&c, depth + 1);
            self.path(root, &c, depth + 1);
            self.close(depth);
        }
        // Here the node is the deepest, or none was found below the one
        // decoded.
        self.first(at, true, depth);
    }
}

/// Lists the arguments of a meta-command that no entry places but an
/// entry's IncludeCondition compares, which the program gives, under
/// `--resolve-open condition-unplaced-argument:argument-value` (undefined
/// 171): its own and its bases'. A decoder never holds their values, so it
/// fails with Undecodable before it would give one, even where it never
/// reaches the condition.
///
/// # Arguments
///
/// * `n`    - The meta-command's node.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// Each argument's value, with the condition that compares it, as
/// written, for the error; the argument's key where no condition does.
pub fn given_undecodable(
    n: &Shared<Node>,
    recs: &Records,
) -> Vec<(Shared<Local>, String)> {
    let mut given: Vec<Shared<Local>> = Vec::new();
    for b in n.chain(recs) {
        for lc in &b.get(recs).given {
            if !given.iter().any(|g| g.same(lc)) {
                given.push(*lc);
            }
        }
    }
    if given.is_empty() {
        return Vec::new();
    }
    let mut conds = Vec::new();
    forward_conds(&n.packet_items(recs), recs, &mut conds);
    given
        .into_iter()
        .map(|lc| {
            let text = conds
                .iter()
                .find(|c| {
                    c.criteria
                        .iter()
                        .flat_map(|t| t.locals(recs))
                        .any(|l| l.same(&lc))
                })
                .map(|c| and_text(&c.criteria, recs))
                .unwrap_or_else(|| lc.get(recs).key.clone());
            (lc, text)
        })
        .collect()
}

/// Gathers the include conditions that a decoder fails with Undecodable
/// on, those inside others and inside transforms too, in packet order,
/// for [`given_undecodable`].
///
/// # Arguments
///
/// * `items` - The items.
/// * `recs`  - The records of the model.
/// * `out`   - The conditions found so far.
fn forward_conds(items: &[Item], recs: &Records, out: &mut Vec<Cond>) {
    for it in items {
        match it {
            Item::Cond(c) => {
                if c.forward {
                    out.push(c.clone());
                }
                forward_conds(&c.items, recs, out);
            }
            Item::Transform(t) => forward_conds(&t.get(recs).items, recs, out),
            _ => {}
        }
    }
}
