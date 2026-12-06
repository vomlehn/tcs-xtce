//! The plan of a packet's codec that every generator renders in its own
//! language: what each of the compiled items asks of a reader or writer,
//! decided once so that the languages' codecs do the same thing, each
//! generator only writing it in its syntax.

use std::sync::Arc;

use num_bigint::BigInt;
use tcsxtce_parse::dump::Shared;
use tcsxtce_parse::model::{
    walk, Check, Cond, Count, DynSize, Fill, Item, Lit, Local, Node, Records,
    Require, Seek, Segment, Span, TailSeek, Term, Transform, VType, Value,
};

use super::common::{mark, written};

/// Seals [`ReadItems`] and [`WriteItems`]: only this crate's generators
/// implement them, so that a kind of item added later can add a method to
/// them without breaking anything outside it.
mod sealed {
    /// What only this crate's generators are.
    pub trait Sealed {}
}

/// Where a seek moves to. Plans, here and below, may gain variants and
/// fields as more of XTCE is supported.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SeekTo {
    /// On from where it is, by the offset: back is allowed.
    Skip,
    /// On from where it is, by the offset, failing if that goes back.
    AheadHere,
    /// The offset from a mark.
    Mark {
        /// The expression for the mark's position: `0` or `m<id>`.
        mark: String,
        /// Whether a place before the current one fails.
        ahead: bool,
    },
}

impl SeekTo {
    /// Names the reader's or writer's method that seeks from a mark.
    ///
    /// # Returns
    ///
    /// `seek_ahead` when going back fails, else `seek`.
    pub fn method(ahead: bool) -> &'static str {
        if ahead {
            "seek_ahead"
        } else {
            "seek"
        }
    }
}

/// Plans where a seek moves to.
///
/// # Arguments
///
/// * `s` - The seek.
///
/// # Returns
///
/// Where.
pub fn seek_to(s: &Seek) -> SeekTo {
    match s.from_start {
        None if s.ahead => SeekTo::AheadHere,
        None => SeekTo::Skip,
        Some(m) => SeekTo::Mark {
            mark: mark(m),
            ahead: s.ahead,
        },
    }
}

/// How far a seek moves, before the span it leaves room for.
#[non_exhaustive]
#[derive(Debug, Clone, Copy)]
pub enum Offset<'m> {
    /// A number of bits, its back already taken off.
    Bits(i64),
    /// The bits another value gives, less `back`.
    Dyn {
        /// The size the other value gives.
        size: &'m DynSize,
        /// The bits to take off it.
        back: i64,
    },
}

/// Plans how far a seek moves.
///
/// # Arguments
///
/// * `s` - The seek.
///
/// # Returns
///
/// Its offset, and the span to take off it, if any.
pub fn seek_offset(s: &Seek) -> (Offset<'_>, Option<&Span>) {
    let off = match &s.offset {
        Count::Int(o) => Offset::Bits(o - s.back),
        Count::Dyn(d) => Offset::Dyn {
            size: d,
            back: s.back,
        },
    };
    (off, s.span.as_ref())
}

/// Where a decoder puts a value it reads.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Store {
    /// In a local declared where it is read.
    Declare,
    /// In a local declared before the include condition it is inside,
    /// which then says the value is present.
    Assign,
}

/// What a value that gives a length does once it is read.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LengthUse {
    /// Nothing: it gives no length.
    None,
    /// Limits the reader to the bytes it gives, less the number.
    Limit(i64),
    /// Notes where the span it gives ends, less the number, for a
    /// LengthEnd to check.
    SpanEnd(i64),
}

/// How a decoder reads one value.
#[non_exhaustive]
#[derive(Debug, Clone, Copy)]
pub struct ReadValue<'m> {
    /// The value.
    pub local: &'m Local,
    /// Whether to note the packet reader's position first, where a
    /// checksum's field is. A checksum is never assembled from segments
    /// (the compiler refuses one), but were it, the position would still
    /// be the packet reader's, taken before reading from the segments.
    pub record_pos: bool,
    /// The bits of its encoding if it is assembled from the segments
    /// read before it, which it is then read from.
    pub assembled: Option<i64>,
    /// What it does if it gives a length.
    pub length: LengthUse,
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
        record_pos: local.checksum,
        assembled: (v.assembled != 0).then_some(v.assembled),
        length: match local.length {
            Some(len) if local.measures => LengthUse::SpanEnd(len),
            Some(len) => LengthUse::Limit(len),
            None => LengthUse::None,
        },
        store: if nested {
            Store::Assign
        } else {
            Store::Declare
        },
    }
}

/// How a decoder reads the items an include condition holds.
#[non_exhaustive]
#[derive(Debug, Clone)]
pub struct ReadCond<'m> {
    /// The values to declare before it, absent until it holds: each it
    /// holds, through the conditions and transforms inside it; none for a
    /// condition inside another, whose values the outermost declares.
    pub declare: Vec<&'m Local>,
    /// The criteria, all of which must hold.
    pub criteria: &'m [Term],
    /// The items it holds.
    pub items: &'m [Item],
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
    let declare = if nested {
        Vec::new()
    } else {
        walk(&c.items, true, recs)
            .into_iter()
            .filter_map(|it| match it {
                Item::Value(v) => Some(v.local.get(recs)),
                _ => None,
            })
            .collect()
    };
    ReadCond {
        declare,
        criteria: &c.criteria,
        items: &c.items,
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
    /// * `bits` - The bits.
    fn read_tail_pad(&mut self, at: &At<'_>, bits: i64);

    /// Checks that a span a length gives ends where the reader is.
    ///
    /// # Arguments
    ///
    /// * `at` - Where the walk stands.
    /// * `l`  - The value whose length gives the span.
    fn read_length_end(&mut self, at: &At<'_>, l: &'m Local);

    /// Reads past bits whose value is fixed.
    ///
    /// # Arguments
    ///
    /// * `at`   - Where the walk stands.
    /// * `bits` - The bits.
    fn read_fixed(&mut self, at: &At<'_>, bits: i64);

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
    fn close_cond(&mut self, at: &At<'_>);

    /// Reads items from what a transform makes of their bytes.
    ///
    /// # Arguments
    ///
    /// * `at` - Where the walk stands.
    /// * `t`  - The transform.
    fn read_transform(&mut self, at: &At<'_>, t: &'m Transform);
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
    for it in items {
        match it {
            Item::Seek(s) => r.read_seek(at, s),
            Item::Mark(m) => r.read_mark(at, m.id),
            Item::Pad(p) => r.read_pad(at, p.bits),
            Item::TailSeek(t) => r.read_tail_seek(at, t),
            Item::LengthEnd(l) => r.read_length_end(at, l.local.get(recs)),
            Item::Transform(t) => r.read_transform(at, t.get(recs)),
            Item::TailPad(p) => r.read_tail_pad(at, p.bits),
            Item::Require(q) => r.read_require(at, q),
            Item::Verify(v) => r.read_verify(at, v.check.get(recs)),
            Item::Fill(f) => r.read_fill(at, f),
            Item::Segment(s) => r.read_segment(at, s.get(recs)),
            Item::Value(v) => r.read_value(at, &read_value(recs, v, at.nested)),
            Item::Cond(c) => {
                let c = read_cond(recs, c, at.nested);
                r.open_cond(at, &c);
                walk_read(r, recs, c.items, &at.inside());
                r.close_cond(at);
            }
            Item::Fixed(f) => r.read_fixed(at, f.bits),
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
    /// A packet length or checksum, which is worked out once the bits it
    /// covers are written: its place is noted and zeros written there.
    Computed(&'m Local),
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

    /// Writes bits whose value is fixed.
    ///
    /// # Arguments
    ///
    /// * `at`    - Where the walk stands.
    /// * `bits`  - The bits.
    /// * `value` - Their value.
    fn write_fixed(&mut self, at: &At<'_>, bits: i64, value: &BigInt);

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

    /// Writes the length of a span into its length field, now that the
    /// span is written.
    ///
    /// # Arguments
    ///
    /// * `at` - Where the walk stands.
    /// * `l`  - The value whose length gives the span.
    fn write_length_end(&mut self, at: &At<'_>, l: &'m Local);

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
    /// * `at`       - Where the walk stands, outside the condition.
    /// * `criteria` - Its criteria, all of which must hold.
    fn open_write_cond(&mut self, at: &At<'_>, criteria: &'m [Term]);

    /// Ends the items an include condition holds.
    ///
    /// # Arguments
    ///
    /// * `at` - Where the walk stands, outside the condition.
    fn close_write_cond(&mut self, at: &At<'_>);

    /// Notes where the bytes a transform is given start.
    ///
    /// # Arguments
    ///
    /// * `at` - Where the walk stands.
    /// * `t`  - The transform.
    fn open_transform(&mut self, at: &At<'_>, t: &'m Transform);

    /// Writes a packet length field, once the bits it counts are written.
    ///
    /// # Arguments
    ///
    /// * `at` - Where the walk stands.
    /// * `l`  - The length field.
    fn write_patch_length(&mut self, at: &At<'_>, l: &'m Shared<Local>);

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
    for it in items {
        match it {
            Item::Seek(s) => w.write_seek(at, s),
            Item::Mark(m) => w.write_mark(at, m.id),
            Item::Fixed(f) => w.write_fixed(at, f.bits, &f.value),
            Item::Pad(p) => w.write_zeros(at, p.bits),
            Item::TailPad(p) => w.write_zeros(at, p.bits),
            Item::TailSeek(t) => w.write_tail_seek(at, t),
            Item::LengthEnd(l) => w.write_length_end(at, l.local.get(recs)),
            Item::Transform(t) => {
                // Its items, then what the transform makes of them.
                let t = t.get(recs);
                w.open_transform(at, t);
                walk_write(w, n, recs, &t.items, at);
                if let Some(l) = &t.length {
                    w.write_patch_length(at, l);
                }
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
                w.open_write_cond(at, &c.criteria);
                walk_write(w, n, recs, &c.items, &at.inside());
                w.close_write_cond(at);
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
            Item::Value(v) => {
                let lc = v.local.get(recs);
                let plan = if lc.computed() {
                    WriteValue::Computed(lc)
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
