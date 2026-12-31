//! Entries' values: where they go, their repeats and subsets, and their
//! sizes and calibrators bound to the values a packet decodes before
//! them, as the Python parser's `location`, `repeat`, `bind` and their
//! kin make them.

use std::sync::Arc;

use crate::generated as x;
use crate::xml::XmlElement;
use num_bigint::BigInt;

use super::criteria::{
    instance_of, walk_members, ArgKey, CondOf, CritRef, NoValueCtx, ValueRules,
    XRef,
};
use super::fit::{ENCODE_ISSUE, REPEAT_ISSUE, SUBSET_ISSUE};
use super::layout::{span_of, static_end};
use super::types::{dyn_units, int_bounds, value_range, IntValue, IntValueRef};
use super::{qname, Compiler, TypeTable};
use crate::dump::{Elem, Shared};
use crate::model::InitialFill;
use crate::model::Records;
use crate::model::MAX_FIELD_BITS;
use crate::model::{
    invalid, unsupported, Alt, ArrayEnc, CalCase, Calibrator, ContextCal,
    CopyField, Count, Criterion, Direct, DynSize, Encoding, EndSeek, Expr,
    Fill, FirstCopy, Fit, InputSetDef, InputSetElem, IntEnc, Item, Key, Lit,
    Local, LookupList, MathOp, NextSeek, Order, PathStep, Result, Seek,
    Skipped, Span, Term, VType, ValueRef,
};
use crate::pyfmt::repr;

/// The `--resolve-open` tag of which copy of a repeated entry a location
/// back from an end places (undefined 177).
pub(crate) const REPEAT_BACK: &str = "repeat-back-location";

/// Says whether an integer encoding is most significant bit first, and
/// big endian, or little endian in whole bytes: what a checksum field may
/// be.
///
/// # Arguments
///
/// * `e` - The encoding.
///
/// # Returns
///
/// Whether it is.
pub(crate) fn plain_order(e: &IntEnc) -> bool {
    !e.lsb
        && (e.order == Order::Be || (e.order == Order::Le && e.bits % 8 == 0))
}

/// Says whether a size is still to be bound to the value that gives it.
///
/// # Arguments
///
/// * `d` - The size.
///
/// # Returns
///
/// Whether it is.
pub(crate) fn unbound(d: &DynSize) -> bool {
    d.local.is_none() && d.lookup.is_none() && d.member.is_none()
}

/// Says whether a calibrator uses other values of the packet, still to be
/// bound.
///
/// # Arguments
///
/// * `cal`  - The calibrator.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// Whether it does.
pub(crate) fn needs_binding(cal: Option<&Calibrator>, recs: &Records) -> bool {
    match cal {
        Some(Calibrator::Context(c)) => !c.bound,
        Some(Calibrator::Math(m)) => {
            let mut refs = Vec::new();
            expr_refs(&m.expr, &mut refs);
            refs.iter().any(|r| r.get(recs).local.is_none())
        }
        Some(Calibrator::Direct(d)) => needs_binding(Some(&d.curve), recs),
        _ => false,
    }
}

/// Lists the other values of the packet an expression uses.
///
/// # Arguments
///
/// * `e`   - The expression.
/// * `out` - Where its ValueRefs go, in the order the tree holds them.
pub(crate) fn expr_refs(e: &Expr, out: &mut Vec<Shared<ValueRef>>) {
    match e {
        Expr::Value(v) => out.push(*v),
        Expr::Op(_, args) => {
            for a in args {
                expr_refs(a, out);
            }
        }
        _ => {}
    }
}

/// Gives a member's type bound where its aggregate is used the room its
/// type has, so that every use of the aggregate holds its values in the
/// same storage: the bound size still says how much is read and
/// written, at most that room.
///
/// # Arguments
///
/// * `bound` - The member's type, bound.
/// * `orig`  - The member's type in the aggregate type.
///
/// # Returns
///
/// `bound`, with the most bytes of a string or binary value `orig` has.
fn keep_storage(bound: Arc<VType>, orig: &Arc<VType>) -> Arc<VType> {
    if Arc::ptr_eq(&bound, orig) {
        return bound;
    }
    let enc = match (&bound.enc, &orig.enc) {
        (Encoding::Binary(b), Encoding::Binary(o)) => {
            Encoding::Binary(crate::model::BinaryEnc {
                bits: o.bits,
                ..b.clone()
            })
        }
        (Encoding::String(b), Encoding::String(o)) => {
            Encoding::String(crate::model::StringEnc {
                max_bits: o.max_bits,
                ..b.clone()
            })
        }
        _ => return bound,
    };
    Arc::new(VType {
        enc,
        ..(*bound).clone()
    })
}

/// Lists the inputs of an InputSet the document gives.
///
/// # Arguments
///
/// * `d` - The InputSet.
///
/// # Returns
///
/// Its inputs, in order.
fn def_inputs(d: &InputSetDef) -> Vec<super::criteria::InputRef<'_>> {
    use super::criteria::InputRef;
    match &d.set {
        InputSetElem::Param(e) => super::criteria::set_inputs(Some(&e.value)),
        InputSetElem::Arg(e) => e
            .value
            .items
            .iter()
            .map(|ch| match ch {
                x::ArgumentInputSetChoice::Constant(c) => InputRef::Const(c),
                x::ArgumentInputSetChoice::InputParameterInstanceRef(p) => {
                    InputRef::Param(p)
                }
                x::ArgumentInputSetChoice::InputArgumentInstanceRef(a) => {
                    InputRef::Arg(a)
                }
            })
            .collect(),
    }
}

/// A LocationInContainerInBits, of a parameter's entry.
#[derive(Debug, Clone, Copy)]
pub(crate) enum LocRef<'b> {
    /// A telemetry entry's.
    P(&'b x::LocationInContainerInBitsType),
    /// A command entry's.
    A(&'b x::ArgumentLocationInContainerInBitsType),
}

/// Lists the bounds of each dimension of a parameter entry's
/// DimensionList.
///
/// # Arguments
///
/// * `dl` - The DimensionList.
///
/// # Returns
///
/// The starting and ending index of each dimension.
pub(crate) fn dims_p(
    dl: &x::DimensionListType,
) -> Vec<(IntValueRef<'_>, IntValueRef<'_>)> {
    dl.dimension
        .iter()
        .map(|d| {
            (
                IntValueRef::P(&d.starting_index),
                IntValueRef::P(&d.ending_index),
            )
        })
        .collect()
}

/// Lists the bounds of each dimension of an argument entry's
/// DimensionList.
///
/// # Arguments
///
/// * `dl` - The DimensionList.
///
/// # Returns
///
/// The starting and ending index of each dimension.
pub(crate) fn dims_a(
    dl: &x::ArgumentDimensionListType,
) -> Vec<(IntValueRef<'_>, IntValueRef<'_>)> {
    dl.dimension
        .iter()
        .map(|d| {
            (
                IntValueRef::A(&d.starting_index),
                IntValueRef::A(&d.ending_index),
            )
        })
        .collect()
}

/// What a value that gives a size or count is: the range (lo, hi) of its
/// whole values, and its type where the size converts from it as a double
/// (a wide integer, a float or an enumeration), else `None`.
type SizeValue = ((BigInt, BigInt), Option<Arc<VType>>);

impl Compiler<'_> {
    /// Makes a new value.
    ///
    /// # Arguments
    ///
    /// * `name` - Its XTCE name.
    /// * `key`  - Its parameter's or argument's qualified name.
    /// * `vt`   - Its type.
    ///
    /// # Returns
    ///
    /// The Local, with the next number.
    pub(crate) fn local(
        &mut self,
        name: &str,
        key: &str,
        vt: Arc<VType>,
    ) -> Shared<Local> {
        let id = self.next_id();
        Shared::new(
            &mut self.recs,
            Local {
                id,
                name: name.into(),
                key: key.into(),
                vtype: Some(vt),
                optional: false,
                checksum: false,
                caller_value: false,
                initial: None,
                fill: InitialFill::Element,
                copy: Vec::new(),
                raw: None,
                raw_members: Vec::new(),
                whole: None,
                withheld: false,
                zero_fill: false,
                constant: Vec::new(),
                table: None,
            },
        )
    }

    /// Compiles an entry's location; one from other values is bound to
    /// the scope and must not move backwards.
    ///
    /// # Arguments
    ///
    /// * `loc`     - The entry's LocationInContainerInBits, or `None`.
    /// * `start`   - The id of the Mark at its container's start.
    /// * `path`    - The key of the SpaceSystem the container is in.
    /// * `scope`   - The Locals decoded before the entry.
    /// * `where_`  - What the container is, for error messages.
    /// * `arg_key` - In a command, gives the key of an argument from its name;
    ///               `None` elsewhere.
    ///
    /// # Returns
    ///
    /// The items that place it: none, a Seek, an EndSeek or a NextSeek.
    ///
    /// # Errors
    ///
    /// Unsupported, if the location is of an unsupported form.
    pub(crate) fn location(
        &mut self,
        loc: Option<LocRef<'_>>,
        start: i64,
        path: &Key,
        scope: &[Shared<Local>],
        where_: &str,
        arg_key: ArgKey<'_>,
    ) -> Result<Vec<Item>> {
        let Some(loc) = loc else {
            return Ok(Vec::new());
        };
        use x::ArgumentLocationInContainerInBitsChoice as AL;
        /// The forms of a location's offset.
        enum Off<'c> {
            /// A FixedValue.
            Fixed(i64),
            /// A DynamicValue.
            Dyn(super::types::DynRef<'c>),
            /// A DiscreteLookupList.
            Lookup(LookupList),
        }
        let (reference, off) = match loc {
            LocRef::P(l) => (
                l.reference_location,
                match &l.choice {
                    x::LocationInContainerInBitsChoice::FixedValue(n) => {
                        Off::Fixed(*n)
                    }
                    x::LocationInContainerInBitsChoice::DynamicValue(d) => {
                        Off::Dyn(super::types::DynRef::P(d))
                    }
                    x::LocationInContainerInBitsChoice::DiscreteLookupList(
                        l,
                    ) => Off::Lookup(LookupList::Param(Elem {
                        value: l.clone(),
                        class: "DiscreteLookupListType",
                    })),
                },
            ),
            LocRef::A(l) => (
                l.reference_location,
                match &l.choice {
                    AL::FixedValue(n) => Off::Fixed(*n),
                    AL::DynamicValue(d) => Off::Dyn(super::types::DynRef::A(d)),
                    AL::DiscreteLookupList(l) => {
                        Off::Lookup(LookupList::Arg(Elem {
                            value: l.clone(),
                            class: "ArgumentDiscreteLookupListType",
                        }))
                    }
                },
            ),
        };
        let reference =
            reference.map(|r| r.as_str()).unwrap_or("previousEntry");
        let off = match off {
            Off::Fixed(n) => Count::Int(n),
            Off::Dyn(d) => {
                let d = self.dyn_size(d, path, "location", where_)?;
                self.bound_location(d, scope, where_, arg_key)?
            }
            Off::Lookup(t) => {
                let d = DynSize {
                    table: Some((path.clone(), t)),
                    ..DynSize::default()
                };
                self.bound_location(d, scope, where_, arg_key)?
            }
        };
        if let Count::Int(o) = off {
            if o < 0
                && (reference == "containerStart"
                    || reference == "containerEnd")
            {
                let side = if reference == "containerStart" {
                    "before"
                } else {
                    "after"
                };
                self.warn(format!(
                    "{where_}: an entry located {o} bits from its \
                     {reference}, {side} the container, which XTCE says is \
                     likely an error"
                ));
            }
        }
        if reference == "nextEntry" {
            self.warn(format!(
                "{where_}: entries located from the next entry \
                 (referenceLocation=\"nextEntry\"), which XTCE 1.2 and 1.3 \
                 propose for deprecation and say should be avoided: locate \
                 each from the container's start or the previous entry \
                 instead"
            ));
        }
        // With --resolve-open overlap:runtime-error, no entry may be
        // placed back over bits already placed.
        let ahead = self.resolve.is("overlap", "runtime-error");
        let seek = |from, off| {
            let mut s = Seek::new(from, off);
            s.ahead = ahead;
            Item::Seek(Box::new(s))
        };
        match reference {
            "containerStart" => Ok(vec![seek(Some(start), off)]),
            "previousEntry" => Ok(match off {
                Count::Int(0) => Vec::new(),
                off => vec![seek(None, off)],
            }),
            "containerEnd" => Ok(vec![Item::EndSeek(EndSeek {
                start,
                offset: off,
                first_copy: None,
            })]),
            _ => Ok(vec![Item::NextSeek(NextSeek {
                offset: off,
                first_copy: None,
                skipped: Vec::new(),
            })]),
        }
    }

    /// Settles which copy of an entry with a RepeatEntry its location
    /// places, where the location goes back from the container's end or
    /// from the next entry and the entry may have more than one copy
    /// (undefined 177): the XTCE 1.3 schema says such a location gives the
    /// entry's end, and nothing says whether that is the end of its last
    /// copy or of its first. `--resolve-open repeat-back-location:reject`
    /// refuses the entry; `last-copy`, which tcs-xtce 0 read, ends the
    /// run of copies, with the gaps between them, there; `first-copy` ends
    /// the first copy there, the others following it.
    ///
    /// # Arguments
    ///
    /// * `out`    - The entry's location, as [`Compiler::location`] gives
    ///              it; under `first-copy` its EndSeek or NextSeek is
    ///              given the copies.
    /// * `rp`     - The entry's RepeatEntry, if it has one.
    /// * `path`   - The key of the SpaceSystem the entry is in.
    /// * `where_` - What the container is, for error messages.
    /// * `entry`  - The entry, as [`super::criteria::entry_text`] names it.
    ///
    /// # Errors
    ///
    /// Unsupported, under `repeat-back-location:reject`; or as
    /// [`Compiler::repeat_values`]'s.
    pub(crate) fn repeat_back(
        &mut self,
        out: &mut [Item],
        rp: Option<RepeatRef<'_>>,
        path: &Key,
        where_: &str,
        entry: &str,
    ) -> Result<()> {
        let Some(rp) = rp else {
            return Ok(());
        };
        let from = match out.last() {
            Some(Item::EndSeek(_)) => "the container's end (containerEnd)",
            Some(Item::NextSeek(_)) => "the next entry (nextEntry)",
            _ => return Ok(()),
        };
        let (count, gap) = self.repeat_values(rp, path, where_)?;
        if matches!(count, IntValue::Int(1)) {
            // One copy: its end is the entry's under every reading.
            return Ok(());
        }
        if self.resolve.is(REPEAT_BACK, "reject") {
            return crate::resolve::rejected(
                REPEAT_BACK,
                where_,
                &format!(
                    "{entry} has a RepeatEntry and is located back from \
                     {from}, and XTCE says such a location gives the end \
                     of the entry without saying whether that is the end \
                     of its last copy or of its first (undefined 177)"
                ),
            );
        }
        if !self.resolve.is(REPEAT_BACK, "first-copy") {
            return Ok(());
        }
        let count = match count {
            IntValue::Int(c) => Count::Int(c),
            IntValue::Dyn(d) => Count::Dyn(d),
        };
        let gap = match gap {
            IntValue::Int(g) => Count::Int(g),
            IntValue::Dyn(d) => Count::Dyn(d),
        };
        let first = Some(FirstCopy { count, gap });
        match out.last_mut() {
            Some(Item::EndSeek(es)) => es.first_copy = first,
            Some(Item::NextSeek(ns)) => ns.first_copy = first,
            _ => unreachable!("a location back from an end"),
        }
        Ok(())
    }

    /// Binds a location's DynSize and bounds it.
    ///
    /// # Arguments
    ///
    /// * `d`       - The DynSize.
    /// * `scope`   - The Locals decoded before the entry.
    /// * `where_`  - What the container is, for error messages.
    /// * `arg_key` - In a command, gives the key of an argument.
    ///
    /// # Returns
    ///
    /// The bound offset.
    ///
    /// # Errors
    ///
    /// As [`Compiler::bind_dyn`]'s.
    pub(crate) fn bound_location(
        &mut self,
        d: DynSize,
        scope: &[Shared<Local>],
        where_: &str,
        arg_key: ArgKey<'_>,
    ) -> Result<Count> {
        let (mut off, rng) = self.bind_dyn(&d, scope, where_, arg_key)?;
        off.max = dyn_units(&off, &rng, MAX_FIELD_BITS);
        Ok(Count::Dyn(Box::new(off)))
    }

    /// Compiles a RepeatEntry's Count, as repeat-count reads it, and its
    /// Offset, 0 when it has none.
    ///
    /// # Arguments
    ///
    /// * `rp`     - The RepeatEntry.
    /// * `path`   - The key of the SpaceSystem it is in.
    /// * `where_` - What it is in, for error messages.
    ///
    /// # Returns
    ///
    /// The number of copies and the bits between them.
    ///
    /// # Errors
    ///
    /// Invalid, if a fixed count isn't positive or a fixed offset is
    /// negative.
    pub(crate) fn repeat_values(
        &mut self,
        rp: RepeatRef<'_>,
        path: &Key,
        where_: &str,
    ) -> Result<(IntValue, IntValue)> {
        if self.resolve.is("repeat-count", "reject") {
            return crate::resolve::rejected(
                "repeat-count",
                where_,
                "a RepeatEntry's Count is the number of entries by one \
                 reading and the number of repeats after the first by \
                 another (contradictory 15)",
            );
        }
        let mut count =
            self.int_value(rp.count, path, "RepeatEntry Count", where_)?;
        if self.resolve.is("repeat-count", "count-extra") {
            // "the original entry + (the original entry × repeat count)"
            // (Element Description, 5.3.3).
            count = match count {
                IntValue::Int(c) if c < 0 => {
                    return invalid(format!(
                        "{where_}: RepeatEntry Count {c} is negative"
                    ))
                }
                IntValue::Int(c) => IntValue::Int(c + 1),
                // One more than the value given, whether a value of the
                // packet or a DiscreteLookupList gives it.
                IntValue::Dyn(d) => IntValue::Dyn(Box::new(DynSize {
                    intercept: d.intercept + 1.0,
                    ..*d
                })),
            };
        }
        if let IntValue::Int(c) = count {
            if c < 1 {
                return invalid(format!(
                    "{where_}: RepeatEntry Count {c} is not positive"
                ));
            }
        }
        let gap = match rp.offset {
            Some(o) => self.int_value(o, path, "RepeatEntry Offset", where_)?,
            None => IntValue::Int(0),
        };
        if let IntValue::Int(g) = gap {
            if g < 0 {
                return invalid(format!(
                    "{where_}: RepeatEntry Offset {g} is negative"
                ));
            }
        }
        Ok((count, gap))
    }

    /// Turns the value of an entry with a RepeatEntry into an array.
    /// A value with an initialValue (its own or its type's) is refused,
    /// as `--resolve-open repeat-initial:reject` says (undefined 64), or,
    /// under `repeat-initial:each`, every copy starts with it: a fixed
    /// count gives an array of that many, and a count another value gives
    /// is fitted to that value's initial value, as `--resolve-open
    /// initial-array-count:current` says (see [`super::fit`]).
    ///
    /// # Arguments
    ///
    /// * `local`  - The entry's value; its type and initial value are
    ///              replaced.
    /// * `rp`     - The entry's RepeatEntry, if it has one.
    /// * `path`   - The key of the SpaceSystem the entry is in.
    /// * `where_` - What it is in, for error messages.
    ///
    /// # Returns
    ///
    /// `local`, its type now an array of the repeats if the count isn't 1.
    ///
    /// # Errors
    ///
    /// Unsupported, if it is a checksum field, or its Count isn't positive
    /// or its Offset negative; Invalid, if it has an initialValue and
    /// `repeat-initial:reject`, or a count another value gives and
    /// `initial-array-count:reject`, refuses it; Unsupported, if its count
    /// can be above 1 and `repeat-encode:reject` refuses it.
    pub(crate) fn repeat(
        &mut self,
        local: Shared<Local>,
        rp: Option<RepeatRef<'_>>,
        path: &Key,
        where_: &str,
    ) -> Result<Shared<Local>> {
        self.repeat_as(local, rp, path, where_, true)
    }

    /// Turns the raw field of a segment entry with a RepeatEntry into an
    /// array, as [`Compiler::repeat`] does a value's. Its repeats are
    /// parts of one value, as `--resolve-open segment-repeat-order` reads
    /// them, not copies each given a value, so `repeat-encode` doesn't
    /// apply to them.
    ///
    /// # Arguments
    ///
    /// * `local`  - The raw field; its type is replaced.
    /// * `rp`     - The entry's RepeatEntry.
    /// * `path`   - The key of the SpaceSystem the entry is in.
    /// * `where_` - What it is in, for error messages.
    ///
    /// # Returns
    ///
    /// `local`, its type now an array of the repeats if the count isn't 1.
    ///
    /// # Errors
    ///
    /// As [`Compiler::repeat`]'s, but for `repeat-encode`.
    pub(crate) fn repeat_segment(
        &mut self,
        local: Shared<Local>,
        rp: RepeatRef<'_>,
        path: &Key,
        where_: &str,
    ) -> Result<Shared<Local>> {
        self.repeat_as(local, Some(rp), path, where_, false)
    }

    /// Turns the value of an entry with a RepeatEntry into an array, as
    /// [`Compiler::repeat`] says.
    ///
    /// # Arguments
    ///
    /// * `local`  - The entry's value; its type and initial value are
    ///              replaced.
    /// * `rp`     - The entry's RepeatEntry, if it has one.
    /// * `path`   - The key of the SpaceSystem the entry is in.
    /// * `where_` - What it is in, for error messages.
    /// * `copies` - Whether the repeats are copies a program gives values
    ///              for, as `--resolve-open repeat-encode` reads them,
    ///              rather than parts of one value.
    ///
    /// # Returns
    ///
    /// `local`, its type now an array of the repeats if the count isn't 1.
    ///
    /// # Errors
    ///
    /// As [`Compiler::repeat`]'s.
    fn repeat_as(
        &mut self,
        local: Shared<Local>,
        rp: Option<RepeatRef<'_>>,
        path: &Key,
        where_: &str,
        copies: bool,
    ) -> Result<Shared<Local>> {
        let Some(rp) = rp else {
            return Ok(local);
        };
        if local.get(&self.recs).computed() {
            return crate::resolve::rejected(
                "repeated-check-field",
                where_,
                &format!(
                    "checksum field {} has a RepeatEntry, and XTCE doesn't \
                     say which bits each copy's value covers (undefined 31)",
                    local.get(&self.recs).name
                ),
            );
        }
        let vt = local.get(&self.recs).vt().clone();
        let (count, gap) = self.repeat_values(rp, path, where_)?;
        let gap = match gap {
            IntValue::Int(g) => Count::Int(g),
            IntValue::Dyn(d) => Count::Dyn(d),
        };
        let count = match count {
            IntValue::Int(1) => return Ok(local),
            IntValue::Int(c) => Count::Int(c),
            // XTCE: "The value must be positive".
            IntValue::Dyn(d) => Count::Dyn(Box::new(DynSize {
                positive: true,
                ..*d
            })),
        };
        let same = copies && self.repeat_encode(&local, &count, where_)?;
        let (start, fill) = if same {
            self.same_initial(&local)
        } else {
            self.repeat_initial(&local, &count, where_)?
        };
        let (shape, size) = match &count {
            Count::Int(c) => (vec![*c], Some(*c)),
            Count::Dyn(_) => (Vec::new(), None),
        };
        let mut nvt = VType::new(
            &vt.key,
            &vt.name,
            "array",
            Encoding::Array(Box::new(ArrayEnc {
                elem: vt.clone(),
                count,
                gap,
                dims: 1,
                starts: vec![0],
                shape,
                sizes: vec![size],
                irregular: false,
                column_major: false,
                same,
            })),
        );
        nvt.doc = vt.doc.clone();
        let l = local.get_mut(&mut self.recs);
        l.vtype = Some(Arc::new(nvt));
        l.initial = start;
        l.fill = fill;
        Ok(local)
    }

    /// Refuses, under `--resolve-open repeat-encode:reject`, the copies of
    /// an entry with a RepeatEntry whose count can be above 1, where XTCE
    /// doesn't say whether encoding takes a value for each copy or one
    /// value written into every copy (ambiguous 107), and says whether
    /// `repeat-encode:same-value` writes one value into every copy. A
    /// count another value gives is taken as able to be above 1, as the
    /// readings give the encoder another interface whatever that value
    /// turns out to be.
    ///
    /// # Arguments
    ///
    /// * `local`  - The entry's value, of one copy's type.
    /// * `count`  - How many copies there are, other than a fixed 1.
    /// * `where_` - What it is in, for error messages.
    ///
    /// # Returns
    ///
    /// Whether encoding writes one value into every copy.
    ///
    /// # Errors
    ///
    /// Unsupported, under `repeat-encode:reject`.
    fn repeat_encode(
        &self,
        local: &Shared<Local>,
        count: &Count,
        where_: &str,
    ) -> Result<bool> {
        if self.resolve.is(ENCODE_ISSUE, "reject") {
            let l = local.get(&self.recs);
            let what = if l.key.contains('#') {
                "argument"
            } else if matches!(
                &l.vt().enc,
                Encoding::Aggregate(a) if a.body.is_some()
            ) {
                "container"
            } else {
                "parameter"
            };
            let times = match count {
                Count::Int(c) => format!("{c} times"),
                Count::Dyn(d) => {
                    format!("as many times as {} gives", repr(&d.name))
                }
            };
            return crate::resolve::rejected(
                ENCODE_ISSUE,
                where_,
                &format!(
                    "a RepeatEntry repeats {what} {} {times}, and XTCE \
                     doesn't say whether encoding takes a value for each \
                     copy or one value written into every copy \
                     (ambiguous 107)",
                    l.key
                ),
            );
        }
        Ok(self.resolve.is(ENCODE_ISSUE, "same-value"))
    }

    /// Gives the initial value of the copies of a repeated value that
    /// encoding writes one value into, as `--resolve-open
    /// repeat-encode:same-value` reads them: the one copy's initialValue
    /// (its own or its type's), which `repeat-initial` doesn't concern,
    /// as there is one value to start, whatever the count.
    ///
    /// # Arguments
    ///
    /// * `local` - The value, its initial value still one copy's.
    ///
    /// # Returns
    ///
    /// The initial value, a list of the one copy's, or `None` for a value
    /// with no initialValue; and what fitting fills out with, which it
    /// never does, as the list's length isn't the count.
    fn same_initial(
        &self,
        local: &Shared<Local>,
    ) -> (Option<Lit>, InitialFill) {
        let start = local
            .get(&self.recs)
            .initial
            .clone()
            .map(|v| Lit::Array(vec![v]));
        (start, InitialFill::Element)
    }

    /// Gives the initial value of a repeated value, as `--resolve-open
    /// repeat-initial` reads its initialValue (undefined 64).
    ///
    /// # Arguments
    ///
    /// * `local`  - The value, its initial value still one copy's.
    /// * `count`  - How many copies there are, more than one.
    /// * `where_` - What it is in, for error messages.
    ///
    /// # Returns
    ///
    /// The initial value of the copies together, and what fitting fills
    /// them out with where another value gives the count (see
    /// [`Local::fill`]): the value each copy starts with; `None` and the
    /// element type's for a value with no initialValue.
    ///
    /// # Errors
    ///
    /// Invalid, as `repeat-initial:reject` rejects a value with an
    /// initialValue, or `initial-array-count:reject` one whose count
    /// another value gives; Unsupported, for one that holds part of an
    /// array whose size another value gives.
    fn repeat_initial(
        &self,
        local: &Shared<Local>,
        count: &Count,
        where_: &str,
    ) -> Result<(Option<Lit>, InitialFill)> {
        let l = local.get(&self.recs);
        let Some(v) = &l.initial else {
            return Ok((None, InitialFill::Element));
        };
        let mut starting = Vec::new();
        let copy = self.copy_initial(l.vt(), &mut starting).is_some();
        // What the RepeatEntry is on, for messages: a meta-command's
        // container is known by the meta-command's key.
        let what = if !copy {
            let kind = if l.key.contains('#') {
                "argument"
            } else {
                "parameter"
            };
            format!("{kind} {}", l.key)
        } else if l.key.ends_with(&format!("/{}", l.name)) {
            format!("the ContainerRefEntry to container {}", l.key)
        } else {
            format!(
                "the ContainerRefEntry to container {} of meta-command {}",
                l.name, l.key
            )
        };
        if self.resolve.is(REPEAT_ISSUE, "reject") {
            let why = if copy {
                format!(
                    "a RepeatEntry on {what}, each copy of which holds \
                     values with an initialValue, their own or their type's \
                     ({}), where XTCE doesn't say what the copies start with \
                     (undefined 64)",
                    starting.join(", ")
                )
            } else {
                format!(
                    "a RepeatEntry on {what}, which has an initialValue (its \
                     own or its type's), where XTCE doesn't say what the \
                     copies start with (undefined 64)"
                )
            };
            return crate::resolve::rejected(REPEAT_ISSUE, where_, &why);
        }
        if l.fill == InitialFill::Within {
            return unsupported(format!(
                "{where_}: a RepeatEntry on {what}, whose DimensionList \
                 holds part of the array, as many elements as another value \
                 gives, and which has an initialValue: tcs-xtce doesn't fit \
                 the initial values of such parts inside repeated copies; \
                 give the DimensionList a FixedValue EndingIndex, or leave \
                 out the initialValue"
            ));
        }
        let each = InitialFill::Copy(v.clone());
        match count {
            Count::Int(c) => {
                Ok((Some(Lit::Array(vec![v.clone(); *c as usize])), each))
            }
            Count::Dyn(d) => {
                if self.resolve.is(super::fit::ARRAY_ISSUE, "reject") {
                    return crate::resolve::rejected(
                        super::fit::ARRAY_ISSUE,
                        where_,
                        &format!(
                            "a RepeatEntry on {what}, whose copies start \
                             with an initialValue (\x02--resolve-open \
                             {REPEAT_ISSUE}:each), and a count {} gives, \
                             where XTCE doesn't say what count to fit the \
                             copies to (undefined 62)",
                            repr(&d.name)
                        ),
                    );
                }
                // No copies yet: fitting fills them out to the count.
                Ok((Some(Lit::Array(Vec::new())), each))
            }
        }
    }

    /// Gives the value each copy of a repeated container starts with, as
    /// `--resolve-open repeat-initial:each` reads it (undefined 64): each
    /// member the initial value of the parameter or argument it holds,
    /// none for one an IncludeCondition makes optional or an assignment
    /// fixes, and an included container's members alike.
    ///
    /// # Arguments
    ///
    /// * `vt`       - The type of one copy: the aggregate of a repeated
    ///                container's entries.
    /// * `starting` - Gets the key of each parameter or argument of the
    ///                copy that has an initial value, for messages.
    ///
    /// # Returns
    ///
    /// The copy's initial value, an aggregate of its members'; `None` if
    /// `vt` isn't a copy of a container, or none of its members has an
    /// initial value.
    pub(crate) fn copy_initial(
        &self,
        vt: &VType,
        starting: &mut Vec<String>,
    ) -> Option<Lit> {
        let Encoding::Aggregate(a) = &vt.enc else {
            return None;
        };
        let body = a.body.as_ref()?;
        let mut any = false;
        let mut vals = Vec::with_capacity(a.members.len());
        for (m, f) in a.members.iter().zip(&body.fields) {
            let v = match f {
                _ if m.fixed.is_some() || m.optional => None,
                CopyField::Value(l) => {
                    let l = l.get(&self.recs);
                    if l.initial.is_some() {
                        starting.push(l.key.clone());
                    }
                    l.initial.clone()
                }
                CopyField::Members(_) => self.copy_initial(&m.vtype, starting),
            };
            any |= v.is_some();
            vals.push(v);
        }
        any.then_some(Lit::Aggregate(vals))
    }

    /// Turns the value of an array entry with a DimensionList into the
    /// subset it gives.
    ///
    /// # Arguments
    ///
    /// * `local`  - The entry's value; its type and initial value are
    ///              replaced.
    /// * `dl`     - The entry's DimensionList, if it has one.
    /// * `path`   - The key of the SpaceSystem the entry is in.
    /// * `where_` - What the entry is in, for error messages.
    ///
    /// # Returns
    ///
    /// `local`, its type now the subset's if the entry has a
    /// DimensionList.
    ///
    /// # Errors
    ///
    /// Unsupported, if the value isn't an array, or the subset has another
    /// number of dimensions or lies outside it, or another value gives
    /// the whole array's size. For a value with an initialValue, Invalid
    /// as `subset-initial:reject` rejects it, or as
    /// `initial-array-count:reject` rejects one whose part's size another
    /// value gives.
    pub(crate) fn subset(
        &mut self,
        local: Shared<Local>,
        dl: Option<Vec<(IntValueRef<'_>, IntValueRef<'_>)>>,
        path: &Key,
        where_: &str,
    ) -> Result<Shared<Local>> {
        let Some(dl) = dl else {
            return Ok(local);
        };
        let vt = local.get(&self.recs).vt().clone();
        let name = local.get(&self.recs).name.clone();
        let Encoding::Array(full) = &vt.enc else {
            return invalid(format!(
                "{where_}: DimensionList on {} value {name}",
                vt.kind
            ));
        };
        let enc = self.dimensions(full.elem.clone(), &dl, path, where_)?;
        if enc.dims != full.dims {
            return invalid(format!(
                "{where_}: {} dimensions for {}-dimensional {name}",
                enc.dims, full.dims
            ));
        }
        for (k, start) in enc.starts.iter().enumerate() {
            if *start < full.starts[k] {
                return invalid(format!(
                    "{where_}: subset of {name} starts before its index {}",
                    full.starts[k]
                ));
            }
            if !full.shape.is_empty()
                && !enc.shape.is_empty()
                && start + enc.shape[k] > full.starts[k] + full.shape[k]
            {
                return invalid(format!(
                    "{where_}: subset of {name} ends after its index {}",
                    full.starts[k] + full.shape[k] - 1
                ));
            }
        }
        // "It's not a subset if its the same size" (XTCE 1.3 schema, line 281):
        // a DimensionList that gives the whole array keeps the whole array's
        // initial value.
        let whole = !full.shape.is_empty()
            && enc.shape == full.shape
            && enc.starts == full.starts;
        let (start, fill) =
            self.subset_initial(&local, full, &enc, whole, where_)?;
        let doc = format!(
            "a subset of {}{}",
            vt.key,
            if vt.doc.is_empty() {
                String::new()
            } else {
                format!("; {}", vt.doc)
            }
        );
        let mut nvt = VType::new(
            &vt.key,
            &vt.name,
            "array",
            Encoding::Array(Box::new(enc)),
        );
        nvt.doc = doc;
        let l = local.get_mut(&mut self.recs);
        l.vtype = Some(Arc::new(nvt));
        l.initial = start;
        l.fill = fill;
        Ok(local)
    }

    /// Notes the whole argument of an ArrayArgumentRefEntry whose
    /// DimensionList gives part of it, so that the generated command's
    /// field holds the whole argument, which the program gives, and
    /// encoding and decoding gather and scatter the part the packet holds
    /// (see [`crate::model::WholeArgument`]). Only an argument and a part
    /// both of a fixed size are noted, as the run-time codec reads only
    /// those from the argument's own slots; the field of any other holds
    /// the part, as before.
    ///
    /// # Arguments
    ///
    /// * `local`   - The entry's value, its type already the part's (see
    ///               [`Self::subset`]).
    /// * `full`    - The argument's own type.
    /// * `initial` - The value the argument starts with.
    pub(crate) fn whole_argument(
        &mut self,
        local: Shared<Local>,
        full: &Arc<VType>,
        initial: Option<Lit>,
    ) {
        let part = local.get(&self.recs).vt().clone();
        if Arc::ptr_eq(&part, full) {
            return;
        }
        let (Encoding::Array(w), Encoding::Array(p)) = (&full.enc, &part.enc)
        else {
            return;
        };
        let fixed = |a: &ArrayEnc| {
            !a.irregular
                && matches!(a.count, Count::Int(_))
                && !a.shape.is_empty()
        };
        if !fixed(w) || !fixed(p) || w.shape.len() != p.shape.len() {
            return;
        }
        if p.shape == w.shape && p.starts == w.starts {
            return;
        }
        // Both list their dimensions in the order the elements are laid
        // out, the last fastest, so the part's elements are taken in
        // that order and each is placed by its indexes in the whole's.
        let total: i64 = p.shape.iter().product();
        let mut at = Vec::with_capacity(usize::try_from(total).unwrap_or(0));
        for place in 0..total {
            let mut rest = place;
            let mut flat = 0;
            let mut stride = 1;
            for k in (0..p.shape.len()).rev() {
                let i = p.starts[k] + rest % p.shape[k] - w.starts[k];
                rest /= p.shape[k];
                flat += i * stride;
                stride *= w.shape[k];
            }
            at.push(usize::try_from(flat).expect("an index inside the array"));
        }
        local.get_mut(&mut self.recs).whole =
            Some(Arc::new(crate::model::WholeArgument {
                vtype: full.clone(),
                initial,
                at,
            }));
    }

    /// Gives the initial value of an array entry that holds part of the
    /// array, as `--resolve-open subset-initial` reads it (undefined 66):
    /// refused, or, under `indices`, the elements of the array's initial
    /// value at the part's indices, in the array type's index space, the
    /// last index fastest. Where another value gives the part's size, the
    /// elements run to the array's end, for fitting to cut, as
    /// `--resolve-open initial-array-count:current` says (see
    /// [`super::fit`]).
    ///
    /// # Arguments
    ///
    /// * `local`  - The value, its initial value still the whole array's.
    /// * `full`   - The whole array's encoding.
    /// * `part`   - The part's encoding.
    /// * `whole`  - Whether the part is the whole array, which XTCE says
    ///              isn't a subset, and keeps its initial value.
    /// * `where_` - What the entry is in, for error messages.
    ///
    /// # Returns
    ///
    /// The part's initial value, and what fitting fills it out with:
    /// nothing where another value gives its size.
    ///
    /// # Errors
    ///
    /// Invalid, as `subset-initial:reject` rejects a value with an
    /// initialValue, or `initial-array-count:reject` one whose part's size
    /// another value gives; Unsupported, where another value gives the
    /// whole array's size.
    fn subset_initial(
        &self,
        local: &Shared<Local>,
        full: &ArrayEnc,
        part: &ArrayEnc,
        whole: bool,
        where_: &str,
    ) -> Result<(Option<Lit>, InitialFill)> {
        let l = local.get(&self.recs);
        let Some(v) = &l.initial else {
            return Ok((None, InitialFill::Element));
        };
        if whole {
            return Ok((Some(v.clone()), InitialFill::Element));
        }
        let what = if l.key.contains('#') {
            "argument"
        } else {
            "parameter"
        };
        if self.resolve.is(SUBSET_ISSUE, "reject") {
            return crate::resolve::rejected(
                SUBSET_ISSUE,
                where_,
                &format!(
                    "a DimensionList on {what} {}, which has an initialValue \
                     (its own or its type's), where XTCE doesn't say which \
                     of the array's elements the entry's part of it starts \
                     with (undefined 66)",
                    l.key
                ),
            );
        }
        if full.shape.is_empty() {
            return unsupported(format!(
                "{where_}: a DimensionList on {what} {}, whose array type's \
                 size another value gives, and which has an initialValue \
                 (\x02--resolve-open {SUBSET_ISSUE}:indices): tcs-xtce doesn't \
                 take part of the initial value of such an array; give the \
                 array type FixedValue dimensions, or leave out the \
                 initialValue",
                l.key
            ));
        }
        if let Count::Dyn(d) = &part.count {
            if self.resolve.is(super::fit::ARRAY_ISSUE, "reject") {
                return crate::resolve::rejected(
                    super::fit::ARRAY_ISSUE,
                    where_,
                    &format!(
                        "a DimensionList on {what} {}, which has an \
                         initialValue whose elements the entry's part of the \
                         array starts with (\x02--resolve-open \
                         {SUBSET_ISSUE}:indices), and a size {} gives, where \
                         XTCE doesn't say what size to fit the part to \
                         (undefined 62)",
                        l.key,
                        repr(&d.name)
                    ),
                );
            }
        }
        let total: i64 = full.shape.iter().product();
        let items = match v {
            Lit::Array(items) if items.len() as i64 == total => items,
            _ => {
                return invalid(format!(
                    "{where_}: the initialValue of {what} {} doesn't give \
                     each of its array's {total} elements: give one value \
                     for each",
                    l.key
                ))
            }
        };
        // The part's size in each dimension; where another value gives
        // it, to the array's end, for fitting to cut.
        let ext: Vec<i64> = (0..full.shape.len())
            .map(|k| {
                let to_end = full.starts[k] + full.shape[k] - part.starts[k];
                part.sizes
                    .get(k)
                    .copied()
                    .flatten()
                    .unwrap_or(to_end)
                    .max(0)
            })
            .collect();
        let count: i64 = ext.iter().product();
        let mut out = Vec::with_capacity(count as usize);
        let mut at = vec![0i64; ext.len()];
        for _ in 0..count {
            let mut flat = 0i64;
            for (k, i) in at.iter().enumerate() {
                let index = part.starts[k] + i - full.starts[k];
                flat = flat * full.shape[k] + index;
            }
            out.push(items[flat as usize].clone());
            // The last index fastest.
            for k in (0..at.len()).rev() {
                at[k] += 1;
                if at[k] < ext[k] {
                    break;
                }
                at[k] = 0;
            }
        }
        let fill = if matches!(part.count, Count::Dyn(_)) {
            InitialFill::Within
        } else {
            InitialFill::Element
        };
        Ok((Some(Lit::Array(out)), fill))
    }

    /// Binds the size or count of a value to what gives it, which must be
    /// decoded before it, and bounds it.
    ///
    /// # Arguments
    ///
    /// * `local`   - The value; its type is replaced.
    /// * `scope`   - The Locals decoded before it.
    /// * `where_`  - What it is in, for error messages.
    /// * `arg_key` - In a command, gives the key of an argument.
    ///
    /// # Returns
    ///
    /// `local`.
    ///
    /// # Errors
    ///
    /// As [`Compiler::bind_sizes`]'s and [`Compiler::bind_calibrators`]'.
    pub(crate) fn bind(
        &mut self,
        local: Shared<Local>,
        scope: &[Shared<Local>],
        where_: &str,
        arg_key: ArgKey<'_>,
    ) -> Result<Shared<Local>> {
        let vt = local.get(&self.recs).vt().clone();
        let vt = self.bind_sizes(&vt, scope, where_, arg_key)?;
        let own = local.get(&self.recs).key.clone();
        let vt =
            self.bind_calibrators(&vt, scope, where_, arg_key, Some(&own))?;
        let name = local.get(&self.recs).name.clone();
        let vt = self.bind_transforms(&vt, scope, where_, arg_key, &name)?;
        local.get_mut(&mut self.recs).vtype = Some(vt);
        Ok(local)
    }

    /// Binds the inputs of the transform algorithms of a type, its array
    /// elements' and aggregate members' too, to the values decoded before
    /// the value, and notes them in the algorithms' hooks.
    ///
    /// # Arguments
    ///
    /// * `vt`      - The type.
    /// * `scope`   - The Locals decoded before the value.
    /// * `where_`  - What it is in, for error messages.
    /// * `arg_key` - In a command, gives the key of an argument.
    /// * `name`    - The value's name, for error messages.
    ///
    /// # Returns
    ///
    /// `vt`, or a copy whose transforms have their inputs.
    ///
    /// # Errors
    ///
    /// As [`Compiler::bytes_hook_inputs`]'s.
    pub(crate) fn bind_transforms(
        &mut self,
        vt: &Arc<VType>,
        scope: &[Shared<Local>],
        where_: &str,
        arg_key: ArgKey<'_>,
        name: &str,
    ) -> Result<Arc<VType>> {
        match &vt.enc {
            Encoding::Aggregate(_) => self.map_members(vt, |c, t| {
                c.bind_transforms(t, scope, where_, arg_key, name)
            }),
            Encoding::Array(e) => {
                let elem = self
                    .bind_transforms(&e.elem, scope, where_, arg_key, name)?;
                if Arc::ptr_eq(&elem, &e.elem) {
                    return Ok(vt.clone());
                }
                Ok(Arc::new(VType {
                    enc: Encoding::Array(Box::new(ArrayEnc {
                        elem,
                        ..*e.clone()
                    })),
                    ..(**vt).clone()
                }))
            }
            Encoding::Xform(e) => {
                let mut x = e.clone();
                let algs = [
                    (x.decode, &e.sets.0, "FromBinaryTransformAlgorithm"),
                    (x.encode, &e.sets.1, "ToBinaryTransformAlgorithm"),
                ];
                let mut bound = [Vec::new(), Vec::new()];
                for (out, (h, set, element)) in bound.iter_mut().zip(algs) {
                    let Some(h) = h else {
                        continue;
                    };
                    let runs = format!(
                        "its {element} {} runs as {name} is decoded or \
                         encoded",
                        h.get(&self.recs).name
                    );
                    let (path, inputs) = match set {
                        Some(d) => (d.path.clone(), def_inputs(d)),
                        None => (Key::new(), Vec::new()),
                    };
                    *out = self.bytes_hook_inputs(
                        h, &inputs, &path, scope, where_, arg_key, &runs,
                    )?;
                }
                if bound.iter().all(|b| b.is_empty()) {
                    return Ok(vt.clone());
                }
                let [d, n] = bound;
                x.decode_inputs = d;
                x.encode_inputs = n;
                Ok(Arc::new(VType {
                    enc: Encoding::Xform(x),
                    ..(**vt).clone()
                }))
            }
            _ => Ok(vt.clone()),
        }
    }

    /// Binds the sizes, counts and gaps of a type that other values give,
    /// its array elements' and aggregate members' too, to the values in
    /// the scope.
    ///
    /// # Arguments
    ///
    /// * `vt`      - The type.
    /// * `scope`   - The Locals decoded before the value.
    /// * `where_`  - What it is in, for error messages.
    /// * `arg_key` - In a command, gives the key of an argument.
    ///
    /// # Returns
    ///
    /// `vt`, or a bounded copy if anything was bound.
    ///
    /// # Errors
    ///
    /// As [`Compiler::bind_dyn`]'s.
    pub(crate) fn bind_sizes(
        &mut self,
        vt: &Arc<VType>,
        scope: &[Shared<Local>],
        where_: &str,
        arg_key: ArgKey<'_>,
    ) -> Result<Arc<VType>> {
        let mut vt = vt.clone();
        if matches!(vt.enc, Encoding::Aggregate(_)) {
            return self.map_members(&vt, |c, t| {
                let b = c.bind_sizes(t, scope, where_, arg_key)?;
                Ok(keep_storage(b, t))
            });
        }
        if let Encoding::Array(e) = &vt.enc {
            let elem = self.bind_sizes(&e.elem, scope, where_, arg_key)?;
            let mut gap = e.gap.clone();
            let mut gap_bound = false;
            if let Count::Dyn(g) = &e.gap {
                if unbound(g) {
                    let (mut b, rng) =
                        self.bind_dyn(g, scope, where_, arg_key)?;
                    b.max = dyn_units(&b, &rng, MAX_FIELD_BITS);
                    gap = Count::Dyn(Box::new(b));
                    gap_bound = true;
                }
            }
            if !Arc::ptr_eq(&elem, &e.elem) || gap_bound {
                let enc = Encoding::Array(Box::new(ArrayEnc {
                    elem,
                    gap,
                    ..*e.clone()
                }));
                vt = Arc::new(VType {
                    enc,
                    ..(*vt).clone()
                });
            }
        }
        if let Some(d) = vt.dyn_size() {
            if unbound(d) {
                let d = d.clone();
                let (b, rng) = self.bind_dyn(&d, scope, where_, arg_key)?;
                vt = Arc::new(self.bound(&vt, b, &rng, where_));
            }
        }
        Ok(vt)
    }

    /// Makes an aggregate type whose members' types a function gives,
    /// keeping the type itself where none changes.
    ///
    /// # Arguments
    ///
    /// * `vt` - The aggregate type.
    /// * `f`  - Gives a member's new type from its type.
    ///
    /// # Returns
    ///
    /// `vt`, or the same type with the new members, which records `vt`'s
    /// type as its origin.
    ///
    /// # Errors
    ///
    /// As `f`'s.
    pub(crate) fn map_members(
        &mut self,
        vt: &Arc<VType>,
        mut f: impl FnMut(&mut Self, &Arc<VType>) -> Result<Arc<VType>>,
    ) -> Result<Arc<VType>> {
        let Encoding::Aggregate(e) = &vt.enc else {
            unreachable!("an aggregate type")
        };
        let mut members = Vec::new();
        for m in &e.members {
            members.push(crate::model::Member {
                vtype: f(self, &m.vtype)?,
                ..m.clone()
            });
        }
        if members
            .iter()
            .zip(&e.members)
            .all(|(a, b)| Arc::ptr_eq(&a.vtype, &b.vtype))
        {
            return Ok(vt.clone());
        }
        Ok(Arc::new(VType {
            enc: Encoding::Aggregate(crate::model::AggregateEnc {
                members,
                ..e.clone()
            }),
            origin: Some(vt.origin.clone().unwrap_or_else(|| vt.clone())),
            ..(**vt).clone()
        }))
    }

    /// Says whether one of several contexts' criteria always holds, so
    /// that a value never lacks a definition where the document gives no
    /// default: a context calibrator (undefined 94) or a context alarm
    /// (incomplete 42). Known where one context's criteria are a single
    /// comparison of a value with a constant by `==` and another's the
    /// same comparison by `!=`, of a value that is never absent. Other
    /// criteria may all fail, as far as tcs-xtce can tell.
    ///
    /// # Arguments
    ///
    /// * `cases` - The criteria of each context, bound.
    ///
    /// # Returns
    ///
    /// Whether they are known to cover every value.
    pub(super) fn always_matches(&self, cases: &[&[Term]]) -> bool {
        let single = |terms: &&[Term]| -> Option<&Criterion> {
            match terms {
                [Term::Criterion(c)] => Some(c.get(&self.recs)),
                _ => None,
            }
        };
        let comps: Vec<&Criterion> = cases
            .iter()
            .filter_map(single)
            .filter(|c| c.other.is_none() && c.value.is_some())
            .filter(|c| !c.local.get(&self.recs).optional)
            .collect();
        comps.iter().any(|a| {
            comps.iter().any(|b| {
                a.op == "=="
                    && b.op == "!="
                    && a.local == b.local
                    && a.path == b.path
                    && a.raw == b.raw
                    && a.value == b.value
            })
        })
    }

    /// Binds the calibrators in a type that use other values of the
    /// packet to those in the scope.
    ///
    /// # Arguments
    ///
    /// * `vt`      - The type.
    /// * `scope`   - The Locals decoded before the value.
    /// * `where_`  - What it is in, for error messages.
    /// * `arg_key` - In a command, gives the key of an argument.
    /// * `own`     - The key of the parameter or argument whose type it is,
    ///               which its calibrator calibrates; `None` for an array
    ///               element's or aggregate member's type, whose calibrator
    ///               calibrates only a part of it.
    ///
    /// # Returns
    ///
    /// `vt`, or a copy with bound copies of its calibrators (its array
    /// elements' and members' too).
    ///
    /// # Errors
    ///
    /// As [`Compiler::bind_cal`]'s.
    pub(crate) fn bind_calibrators(
        &mut self,
        vt: &Arc<VType>,
        scope: &[Shared<Local>],
        where_: &str,
        arg_key: ArgKey<'_>,
        own: Option<&str>,
    ) -> Result<Arc<VType>> {
        match &vt.enc {
            Encoding::Array(e) => {
                let elem = self
                    .bind_calibrators(&e.elem, scope, where_, arg_key, None)?;
                if Arc::ptr_eq(&elem, &e.elem) {
                    return Ok(vt.clone());
                }
                Ok(Arc::new(VType {
                    enc: Encoding::Array(Box::new(ArrayEnc {
                        elem,
                        ..*e.clone()
                    })),
                    ..(**vt).clone()
                }))
            }
            Encoding::Aggregate(_) => self.map_members(vt, |c, t| {
                c.bind_calibrators(t, scope, where_, arg_key, None)
            }),
            _ => {
                if !needs_binding(vt.calibrator.as_ref(), &self.recs) {
                    return Ok(vt.clone());
                }
                let cal = vt.calibrator.clone().unwrap();
                let own = own.map(|p| (p, vt.key.as_str()));
                let cal = self.bind_cal(&cal, scope, where_, arg_key, own)?;
                Ok(Arc::new(VType {
                    calibrator: Some(cal),
                    ..(**vt).clone()
                }))
            }
        }
    }

    /// Binds a calibrator to the values in the scope.
    ///
    /// # Arguments
    ///
    /// * `cal`     - The calibrator.
    /// * `scope`   - The Locals decoded before the value.
    /// * `where_`  - What it is in, for error messages.
    /// * `arg_key` - In a command, gives the key of an argument.
    /// * `own`     - The key of the parameter or argument it calibrates, as
    ///               [`Compiler::bind_calibrators`] gives it, and of the
    ///               type that has the calibrator.
    ///
    /// # Returns
    ///
    /// A bound copy of a ContextCal or MathOp; any other calibrator as it
    /// is.
    ///
    /// # Errors
    ///
    /// Unsupported, if a context depends on a checksum field, or a value a
    /// math operation uses can't be.
    pub(crate) fn bind_cal(
        &mut self,
        cal: &Calibrator,
        scope: &[Shared<Local>],
        where_: &str,
        arg_key: ArgKey<'_>,
        own: Option<(&str, &str)>,
    ) -> Result<Calibrator> {
        match cal {
            Calibrator::Context(c) => {
                let mut cases = Vec::new();
                for case in &c.cases {
                    let (path, mc, k) = match case {
                        CalCase::Unbound(p, m, k) => (p, m, k),
                        CalCase::Bound(..) => unreachable!("an unbound case"),
                    };
                    // One on a parameter the packet doesn't carry before
                    // it is refused as not yet supported (undefined 168).
                    let outer = self.condition.replace(CondOf::Named {
                        what: "a context calibrator's ContextMatch".into(),
                        ctx: NoValueCtx::Decode,
                        judged: None,
                    });
                    let terms = self.match_(
                        CritRef::context(&mc.value),
                        path,
                        scope,
                        where_,
                        arg_key,
                    );
                    self.condition = outer;
                    let terms = terms?;
                    for lc in terms.iter().flat_map(|t| t.locals(&self.recs)) {
                        if lc.get(&self.recs).computed() {
                            return unsupported(format!(
                                "{where_}: a context calibrator on checksum \
                                 field {}",
                                lc.get(&self.recs).name
                            ));
                        }
                    }
                    let k = self.bind_cal(k, scope, where_, arg_key, own)?;
                    cases.push(CalCase::Bound(terms, k));
                }
                let default = match &c.default {
                    Some(d) => Some(Box::new(
                        self.bind_cal(d, scope, where_, arg_key, own)?,
                    )),
                    None => None,
                };
                let bound: Vec<&[Term]> = cases
                    .iter()
                    .filter_map(|c| match c {
                        CalCase::Bound(t, _) => Some(t.as_slice()),
                        CalCase::Unbound(..) => None,
                    })
                    .collect();
                if c.no_default
                    && self.resolve.is("context-no-match", "reject")
                    && !self.always_matches(&bound)
                {
                    return crate::resolve::rejected(
                        "context-no-match",
                        where_,
                        "its encoding has context calibrators and no \
                         DefaultCalibrator, and none of the contexts' \
                         criteria may hold: XTCE doesn't say whether the \
                         value is then its raw value or in error \
                         (undefined 94); give a DefaultCalibrator, or \
                         contexts that compare one value with a constant \
                         by == and by !=",
                    );
                }
                // Under validity-effect:withhold-calibration (undefined
                // 119) the cases see a value withheld by its
                // ValidityCondition as absent.
                let read: Vec<Term> = cases
                    .iter()
                    .flat_map(|c| match c {
                        CalCase::Bound(t, _) => t.clone(),
                        CalCase::Unbound(..) => Vec::new(),
                    })
                    .collect();
                let held = self.held_validity(&read, scope, where_, arg_key)?;
                Ok(Calibrator::Context(ContextCal {
                    cases,
                    default,
                    bound: true,
                    refuse_unmatched: c.refuse_unmatched,
                    no_default: c.no_default,
                    held,
                }))
            }
            Calibrator::Math(m) => Ok(Calibrator::Math(MathOp {
                expr: self.bind_expr(&m.expr, scope, where_, arg_key, own)?,
            })),
            Calibrator::Direct(d) => Ok(Calibrator::Direct(Direct {
                curve: Box::new(
                    self.bind_cal(&d.curve, scope, where_, arg_key, own)?,
                ),
            })),
            other => Ok(other.clone()),
        }
    }

    /// Binds the values a MathOperationCalibrator's tree uses.
    ///
    /// # Arguments
    ///
    /// * `e`       - The tree, or a subtree.
    /// * `scope`   - The Locals decoded before the value.
    /// * `where_`  - What it is in, for error messages.
    /// * `arg_key` - In a command, gives the key of an argument.
    /// * `own`     - The key of the parameter it calibrates, as
    ///               [`Compiler::bind_calibrators`] gives it, and of the
    ///               type that has the calibrator.
    ///
    /// # Returns
    ///
    /// A copy whose ValueRefs hold the Locals they use, and in which an
    /// operand naming the raw value of the parameter calibrated is that
    /// raw value, the value calibrated (see `own_operand`).
    ///
    /// # Errors
    ///
    /// Unsupported, if a value used is optional or isn't a number, or is
    /// the calibrated value of the parameter calibrated.
    pub(crate) fn bind_expr(
        &mut self,
        e: &Expr,
        scope: &[Shared<Local>],
        where_: &str,
        arg_key: ArgKey<'_>,
        own: Option<(&str, &str)>,
    ) -> Result<Expr> {
        match e {
            Expr::Const(_) | Expr::Raw => Ok(e.clone()),
            Expr::Op(op, args) => {
                let mut out = Vec::new();
                for a in args {
                    out.push(self.bind_expr(a, scope, where_, arg_key, own)?);
                }
                Ok(Expr::Op(op.clone(), out))
            }
            Expr::Value(r) => {
                let (rf, path) = {
                    let r = r.get(&self.recs);
                    (r.ref_.clone(), r.path.clone())
                };
                if let Some(e) =
                    self.own_operand(&rf.value, &path, scope, where_, own)?
                {
                    return Ok(e);
                }
                self.forward_operand(&rf.value, &path, scope, where_)?;
                // A whole array or aggregate is found, for math_operand to
                // refuse.
                let (local, member, vt, name) = self.value_ref_whole(
                    &XRef::param(&rf.value),
                    &path,
                    scope,
                    where_,
                    arg_key,
                    "a MathOperationCalibrator's ParameterInstanceRefOperand \
                     naming",
                )?;
                if local.get(&self.recs).optional {
                    return unsupported(format!(
                        "{where_}: MathOperationCalibrator uses {name}, which \
                         has an IncludeCondition"
                    ));
                }
                self.math_operand(
                    &vt,
                    rf.value.use_calibrated_value != Some(false),
                    &name,
                    &format!("{where_}: MathOperationCalibrator"),
                )?;
                let (vt, raw) = self.raw_operand(
                    rf.value.use_calibrated_value,
                    vt,
                    &local,
                    &member,
                    &name,
                    &format!("{where_}: MathOperationCalibrator"),
                )?;
                Ok(Expr::Value(Shared::new(
                    &mut self.recs,
                    ValueRef {
                        ref_: rf,
                        path,
                        local: Some(local),
                        member,
                        vtype: Some(vt),
                        raw,
                    },
                )))
            }
        }
    }

    /// Reads which value a MathOperation's ParameterInstanceRefOperand
    /// names, in a MathOperationCalibrator or a MathAlgorithm alike:
    /// `useCalibratedValue` false names the raw value, which differs from
    /// the value where a calibrator gives it (XTCE 1.3 schema,
    /// MathOperationCalibratorType: "If the raw value is needed, specify
    /// it explicitly using ParameterInstanceRefOperand"; the Green Book,
    /// 3.4.4), and decoding and encoding then keep it beside the value, as
    /// for a comparison of it. Another raw value is the value's own (see
    /// [`Compiler::math_operand`]).
    ///
    /// # Arguments
    ///
    /// * `use_calibrated` - The operand's `useCalibratedValue`, if given.
    /// * `vt`             - The type of the value it names.
    /// * `local`          - The value.
    /// * `member`         - The member and element steps into it; empty
    ///                      for the whole value.
    /// * `name`           - The value's name, for messages.
    /// * `what`           - What the operand is in, for messages.
    ///
    /// # Returns
    ///
    /// The type of the value the operand reads, and whether it is the raw
    /// value kept beside the value (see [`ValueRef::raw`]).
    ///
    /// # Errors
    ///
    /// As [`super::criteria::raw_form`] and [`Compiler::keep_raw`].
    pub(super) fn raw_operand(
        &mut self,
        use_calibrated: Option<bool>,
        vt: Arc<VType>,
        local: &Shared<Local>,
        member: &[PathStep],
        name: &str,
        what: &str,
    ) -> Result<(Arc<VType>, bool)> {
        if use_calibrated != Some(false) || vt.calibrator.is_none() {
            return Ok((vt, false));
        }
        match super::criteria::raw_form(&vt, name, what)? {
            super::criteria::RawForm::Kept(t) => {
                self.keep_raw(local, member, &t, name, what)?;
                Ok((t, true))
            }
            _ => Ok((vt, false)),
        }
    }

    /// Reads a MathOperationCalibrator's ParameterInstanceRefOperand that
    /// names the current value of the parameter the calibrator calibrates
    /// (not an earlier copy of it in the packet). With
    /// `useCalibratedValue="false"` it names the raw value, the value
    /// being calibrated: the schema's MathOperationCalibratorType says
    /// "If the raw value is needed, specify it explicitly using
    /// ParameterInstanceRefOperand" (XTCE 1.3 schema, line 2866). Its
    /// calibrated value, which useCalibratedValue's default asks for, is either
    /// the value the calibrator computes or the one it computed before
    /// (ambiguous 23): refused under `--resolve-open calibrated-self:reject`,
    /// and as a loop under `calibrated-self:circular`.
    ///
    /// # Arguments
    ///
    /// * `r`      - The operand.
    /// * `path`   - The key of the SpaceSystem it is written in.
    /// * `scope`  - The Locals decoded before the value.
    /// * `where_` - What it is in, for error messages.
    /// * `own`    - The key of the parameter calibrated, if known, and of
    ///              the type that has the calibrator.
    ///
    /// # Returns
    ///
    /// [`Expr::Raw`] if it names the raw value calibrated; `None` if it
    /// names another value, for [`Compiler::bind_expr`] to bind.
    ///
    /// # Errors
    ///
    /// Unsupported, if it names the calibrated value of the parameter
    /// calibrated, under `calibrated-self:reject`; Cycle, under
    /// `calibrated-self:circular`; invalid, if it names no parameter.
    fn own_operand(
        &self,
        r: &x::ParameterInstanceRefType,
        path: &Key,
        scope: &[Shared<Local>],
        where_: &str,
        own: Option<(&str, &str)>,
    ) -> Result<Option<Expr>> {
        let Some((own, ty)) = own else {
            return Ok(None);
        };
        let (key, members) = self.param_ref(&r.parameter_ref, path)?;
        if r.instance.unwrap_or(0) != 0
            || !members.is_empty()
            || qname(&key) != own
            || scope.iter().any(|l| l.get(&self.recs).key == own)
        {
            return Ok(None);
        }
        if r.use_calibrated_value == Some(false) {
            return Ok(Some(Expr::Raw));
        }
        if self.resolve.is("calibrated-self", "circular") {
            return Err(crate::model::Error::Cycle(
                format!(
                    "{where_}: a loop: the MathOperationCalibrator of type \
                     {ty} calibrates {own}, and its \
                     ParameterInstanceRefOperand names the calibrated value \
                     of {own}, which is what the calibrator computes, so \
                     the value depends on itself (useCalibratedValue is \
                     true when it isn't given): to use the raw value being \
                     calibrated, give the operand useCalibratedValue=\"false\""
                )
                .into(),
            ));
        }
        crate::resolve::rejected(
            "calibrated-self",
            where_,
            &format!(
                "the MathOperationCalibrator of type {ty} calibrates {own}, \
                 and its ParameterInstanceRefOperand names the calibrated \
                 value of {own} (useCalibratedValue is true when it isn't \
                 given), which may be the value the calibrator is computing \
                 or the one it computed for the packet before (ambiguous \
                 23): to use the raw value being calibrated, give the \
                 operand useCalibratedValue=\"false\""
            ),
        )
    }

    /// Refuses a MathOperationCalibrator's ParameterInstanceRefOperand
    /// naming a parameter the packet decodes after the value calibrated,
    /// which has no value yet when the calibrator runs (undefined 85),
    /// under `--resolve-open hook-input-order:reject`, its only
    /// resolution.
    ///
    /// # Arguments
    ///
    /// * `r`      - The operand.
    /// * `path`   - The key of the SpaceSystem it is written in.
    /// * `scope`  - The Locals decoded before the value.
    /// * `where_` - What it is in, for error messages.
    ///
    /// # Errors
    ///
    /// Unsupported, if it names such a parameter; invalid, if it names no
    /// parameter.
    fn forward_operand(
        &self,
        r: &x::ParameterInstanceRefType,
        path: &Key,
        scope: &[Shared<Local>],
        where_: &str,
    ) -> Result<()> {
        let (key, _) = self.param_ref(&r.parameter_ref, path)?;
        let pkey = qname(&key);
        if !self.ahead.contains(&pkey)
            || scope.iter().any(|l| l.get(&self.recs).key == pkey)
        {
            return Ok(());
        }
        crate::resolve::rejected_only(
            "hook-input-order",
            where_,
            &format!(
                "a MathOperationCalibrator's ParameterInstanceRefOperand \
                 names {pkey}, which the packet decodes after the value \
                 the calibrator calibrates, so it has no value yet when \
                 the calibrator runs (undefined 85): put {pkey} before \
                 that value in the packet, or name a value decoded before \
                 it"
            ),
        )
    }

    /// Checks that a value can be an operand of a MathOperation, whose
    /// operators XTCE defines on numbers only (undefined 56): a number, an
    /// enumeration (its integer value) or a boolean (1 or 0), but an
    /// absolute time only under `--resolve-open time-operand:type-epoch`,
    /// and never a string, binary data, an array or an aggregate.
    ///
    /// # Arguments
    ///
    /// * `vt`         - The value's type.
    /// * `calibrated` - Whether its calibrated value is used.
    /// * `name`       - The value, for error messages.
    /// * `where_`     - What uses it, for error messages.
    ///
    /// # Errors
    ///
    /// Invalid, if it can't be.
    pub(crate) fn math_operand(
        &self,
        vt: &VType,
        calibrated: bool,
        name: &str,
        where_: &str,
    ) -> Result<()> {
        if !matches!(vt.kind.as_str(), "int" | "float" | "enum" | "bool") {
            return crate::resolve::rejected(
                "operand-kind",
                where_,
                &format!(
                    "operand {name} is a {} value, but XTCE defines \
                     its math operators on numbers only (undefined 56): use a \
                     number, an enumeration or a boolean",
                    vt.kind
                ),
            );
        }
        if vt.absolute_time
            && calibrated
            && !self.resolve.is("time-operand", "type-epoch")
        {
            return crate::resolve::rejected(
                "time-operand",
                where_,
                &format!(
                    "operand {name} is an absolute time, which XTCE gives \
                 no number for (undefined 56); type-epoch takes its \
                 seconds since its own type's reference time"
                ),
            );
        }
        Ok(())
    }

    /// Binds a DynSize to the values in the scope, with the StartingIndex
    /// it subtracts and the other dimensions' sizes it multiplies in.
    ///
    /// # Arguments
    ///
    /// * `d`       - The DynSize.
    /// * `scope`   - The Locals decoded before the value it sizes.
    /// * `where_`  - What it is in, for error messages.
    /// * `arg_key` - In a command, gives the key of an argument.
    ///
    /// # Returns
    ///
    /// A bound copy, and the range (lo, hi) of the value it adjusts; its
    /// `minus` has its `low`, and each of its `times` its `max`.
    ///
    /// # Errors
    ///
    /// Unsupported, if a value it names isn't there, or can't give a
    /// size.
    pub(crate) fn bind_dyn(
        &mut self,
        d: &DynSize,
        scope: &[Shared<Local>],
        where_: &str,
        arg_key: ArgKey<'_>,
    ) -> Result<(DynSize, (BigInt, BigInt))> {
        let (mut b, rng) = self.bind_one(d, scope, where_, arg_key)?;
        if let Some(m) = &d.minus {
            let (mut mb, mr) = self.bind_one(m, scope, where_, arg_key)?;
            let f = |v: &BigInt| {
                num_traits::ToPrimitive::to_f64(v).unwrap_or(f64::INFINITY)
            };
            mb.low =
                (mb.slope * f(&mr.0)).min(mb.slope * f(&mr.1)) + mb.intercept;
            b.minus = Some(Box::new(mb));
        }
        let mut times = Vec::new();
        for t in &d.times {
            let (tb, tr) = self.bind_dyn(t, scope, where_, arg_key)?;
            let mut tb = tb;
            tb.max = dyn_units(&tb, &tr, MAX_FIELD_BITS);
            times.push(tb);
        }
        b.times = times;
        Ok((b, rng))
    }

    /// Binds one value of a DynSize to the values in the scope.
    ///
    /// # Arguments
    ///
    /// * `d`       - The DynSize.
    /// * `scope`   - The Locals decoded before the value it sizes.
    /// * `where_`  - What it is in, for error messages.
    /// * `arg_key` - In a command, gives the key of an argument.
    ///
    /// # Returns
    ///
    /// A bound copy, and the range (lo, hi) of the value it adjusts.
    ///
    /// # Errors
    ///
    /// Unsupported, if the value it names isn't there, or can't give a
    /// size.
    fn bind_one(
        &mut self,
        d: &DynSize,
        scope: &[Shared<Local>],
        where_: &str,
        arg_key: ArgKey<'_>,
    ) -> Result<(DynSize, (BigInt, BigInt))> {
        if let Some((path, table)) = &d.table {
            let (crits, default): (Vec<(CritRef<'_>, i64)>, i64) = match table {
                LookupList::Param(t) => (
                    t.value
                        .discrete_lookup
                        .iter()
                        .map(|lk| (CritRef::lookup(lk), lk.value))
                        .collect(),
                    t.value.default_value,
                ),
                LookupList::Arg(t) => (
                    t.value
                        .discrete_lookup
                        .iter()
                        .map(|lk| (CritRef::arg_lookup(lk), lk.value))
                        .collect(),
                    t.value.default_value,
                ),
            };
            let mut lookup = Vec::new();
            // One on a parameter the packet doesn't carry before it is
            // refused as not yet supported (undefined 168).
            let outer = self.condition.replace(CondOf::Named {
                what: "a DiscreteLookup".into(),
                ctx: NoValueCtx::Decode,
                judged: None,
            });
            let mut got = Ok(());
            for (c, value) in crits {
                match self.match_(c, path, scope, where_, arg_key) {
                    Ok(terms) => lookup.push((terms, value)),
                    Err(e) => {
                        got = Err(e);
                        break;
                    }
                }
            }
            self.condition = outer;
            got?;
            for (crit, _) in &lookup {
                for lc in crit.iter().flat_map(|c| c.locals(&self.recs)) {
                    if lc.get(&self.recs).computed() {
                        return checksum_size(where_, &lc.get(&self.recs).name);
                    }
                    if lc.get(&self.recs).optional {
                        return unsupported(format!(
                            "{where_}: a size or count from a \
                             DiscreteLookupList whose criteria compare {}, \
                             which has an IncludeCondition and so may be \
                             absent. XTCE doesn't say what size an absent \
                             value gives (undefined 72), and tcs-xtce \
                             doesn't check for one in a lookup's criteria \
                             under either reading of \x02--resolve-open \
                             size-absent (see Limitations in the manual): \
                             compare a value without an IncludeCondition",
                            lc.get(&self.recs).name
                        ));
                    }
                }
            }
            let values: Vec<i64> = lookup
                .iter()
                .map(|l| l.1)
                .chain(std::iter::once(default))
                .collect();
            let rng = (
                BigInt::from(*values.iter().min().unwrap()),
                BigInt::from(*values.iter().max().unwrap()),
            );
            return Ok((
                DynSize {
                    lookup: Some(lookup),
                    default,
                    ..d.clone()
                },
                rng,
            ));
        }
        let (key, name) = if let Some(arg) = &d.arg {
            let Some(ak) = arg_key else {
                return invalid(format!(
                    "{where_}: size from argument {} outside a command",
                    repr(arg)
                ));
            };
            let key = match ak(arg) {
                Err(_) if !d.names_member.is_empty() => {
                    return unsupported(format!(
                        "{where_}: an array in aggregate type {} is counted \
                         by ArgumentInstanceRef {}, which names no argument \
                         of the command but a member of an aggregate around \
                         the array. XTCE's ArgumentInstanceRef names an \
                         argument; give \x01--match-implementation \
                         member-reference:yamcs to read it as the member, as \
                         Yamcs does",
                        d.names_member,
                        repr(arg)
                    ));
                }
                k => k?,
            };
            (key, arg.clone())
        } else if let Some(k) = &d.key {
            (k.clone(), k.clone())
        } else {
            return invalid(format!(
                "{where_}: unresolved parameter reference {}",
                repr(&d.name)
            ));
        };
        let Some(r) = instance_of(
            scope,
            &key,
            d.instance,
            where_,
            &self.resolve,
            &self.recs,
        )?
        else {
            return unsupported(format!(
                "{where_}: size or count from {name}, which is not decoded \
                 before it"
            ));
        };
        if r.get(&self.recs).computed() {
            return checksum_size(where_, &name);
        }
        if r.get(&self.recs).optional
            && self.resolve.is("size-absent", "reject")
        {
            return crate::resolve::rejected(
                "size-absent",
                where_,
                &format!(
                    "a size or count from {name}, which has an \
                 IncludeCondition and so may be absent, but XTCE doesn't \
                 say what size an absent value gives (undefined 72); \
                 runtime-error makes decoding and encoding fail with \
                 Missing when it is absent"
                ),
            );
        }
        let rvt = r.get(&self.recs).vt().clone();
        let (member, vt) = walk_members(
            &rvt,
            &d.members,
            &format!("{where_}: size or count from {}", d.name),
        )?;
        let shown = if d.name.is_empty() { &name } else { &d.name };
        let (rng, wide) = self.size_value(&vt, shown, where_)?;
        Ok((
            DynSize {
                local: Some(r),
                path: member,
                wide_type: wide,
                ..d.clone()
            },
            rng,
        ))
    }

    /// Checks that a value can give a size or count, as `--resolve-open
    /// size-value` says: an integer always; a float or an enumeration (by
    /// its integer value) only under `size-value:whole-number`, as XTCE doesn't
    /// say what a size that isn't a whole number is (undefined 71); and
    /// nothing else, a time included.
    ///
    /// # Arguments
    ///
    /// * `vt`     - The value's type.
    /// * `name`   - The value, for error messages.
    /// * `where_` - What it sizes, for error messages.
    ///
    /// # Returns
    ///
    /// The range (lo, hi) of the value, and the type a value that isn't
    /// an integer of at most 64 bits is made a double by.
    ///
    /// # Errors
    ///
    /// Unsupported, if the value can't give one, naming the reading that
    /// takes it where there is one.
    pub(crate) fn size_value(
        &self,
        vt: &Arc<VType>,
        name: &str,
        where_: &str,
    ) -> Result<SizeValue> {
        if vt.kind == "int" {
            let wide = if vt.wide() { Some(vt.clone()) } else { None };
            return Ok((int_bounds(vt), wide));
        }
        let time = vt.absolute_time || vt.relative_time;
        if time || !matches!(vt.kind.as_str(), "float" | "enum") {
            let kind = if time { "time" } else { vt.kind.as_str() };
            return unsupported(format!(
                "{where_}: size or count from {kind} value {name}, but only \
                 a number can give one: use an integer"
            ));
        }
        if self.resolve.is("size-value", "reject") {
            let kind = if vt.kind == "enum" {
                "an enumeration"
            } else {
                "a float"
            };
            return crate::resolve::rejected(
                "size-value",
                where_,
                &format!(
                    "a size or count from {name}, {kind} rather than an \
                 integer, but XTCE doesn't say what a size that isn't a \
                 whole number is (undefined 71); whole takes it when it \
                 is a whole number, an enumeration by its integer value"
                ),
            );
        }
        let rng = if vt.kind == "enum" {
            value_range(vt)
        } else {
            float_bounds(vt)
        };
        Ok((rng, Some(vt.clone())))
    }

    /// Makes a new value of a parameter, for an entry that holds it.
    ///
    /// # Arguments
    ///
    /// * `ref_` - The reference to the parameter.
    /// * `path` - The key of the SpaceSystem the reference is written in.
    ///
    /// # Returns
    ///
    /// The Local, with the parameter's type.
    ///
    /// # Errors
    ///
    /// Unsupported, if the reference or the parameter's type doesn't
    /// resolve, the type isn't supported, or the parameter has
    /// AncillaryData of a removed tcs-xtce extension.
    pub(crate) fn param_local(
        &mut self,
        ref_: &str,
        path: &[String],
    ) -> Result<Shared<Local>> {
        let pkey = self.resolve_param(ref_, path)?;
        let name = self.params.get(&pkey).expect("a parameter").1.name.clone();
        let (vt, initial) = self.param_parts(&pkey)?;
        let local = self.local(&name, &qname(&pkey), vt);
        local.get_mut(&mut self.recs).initial = initial;
        Ok(local)
    }

    /// Compiles what a parameter is apart from where it is: its type and
    /// its initial value.
    ///
    /// # Arguments
    ///
    /// * `pkey` - The parameter's key.
    ///
    /// # Returns
    ///
    /// The type and the initial value.
    ///
    /// # Errors
    ///
    /// Invalid, if the type reference doesn't resolve or a value is wrong;
    /// Unsupported, if the type isn't supported.
    pub(crate) fn param_parts(
        &mut self,
        pkey: &Key,
    ) -> Result<(Arc<VType>, Option<crate::model::Lit>)> {
        self.param_parts_as(pkey, true)
    }

    /// Compiles what a parameter is apart from where it is, as
    /// [`Self::param_parts`] does, for a value only read or set, never
    /// laid out in a packet, whose type needs no data encoding (see
    /// [`Self::value_vtype`]).
    ///
    /// # Arguments
    ///
    /// * `pkey` - The parameter's key.
    ///
    /// # Returns
    ///
    /// The type and the initial value.
    ///
    /// # Errors
    ///
    /// As [`Self::param_parts`]'s.
    pub(crate) fn param_value_parts(
        &mut self,
        pkey: &Key,
    ) -> Result<(Arc<VType>, Option<crate::model::Lit>)> {
        self.param_parts_as(pkey, false)
    }

    /// Compiles what a parameter is apart from where it is, for
    /// [`Self::param_parts`] and [`Self::param_value_parts`].
    ///
    /// # Arguments
    ///
    /// * `pkey` - The parameter's key.
    /// * `laid` - Whether a packet may lay its value out, which needs its
    ///            type to have a data encoding.
    ///
    /// # Returns
    ///
    /// The type and the initial value.
    ///
    /// # Errors
    ///
    /// As [`Self::param_parts`]'s.
    fn param_parts_as(
        &mut self,
        pkey: &Key,
        laid: bool,
    ) -> Result<(Arc<VType>, Option<crate::model::Lit>)> {
        self.reach(super::Checked::Param, pkey);
        let (ppath, p) = self.params.get(pkey).expect("a parameter").clone();
        let tkey = self.resolve_type(
            &p.parameter_type_ref,
            &ppath,
            TypeTable::Param,
            "parameter type",
        )?;
        let vt = if laid {
            self.vtype(&tkey, TypeTable::Param)?
        } else {
            let room = self.session_room.get(&qname(pkey)).copied();
            self.value_vtype(&tkey, TypeTable::Param, room)?
        };
        super::refuse_own_ancillary(
            &|w| p.write_xml(w, "Parameter"),
            &format!("parameter {}", qname(pkey)),
        )?;
        // The parameter's initialValue takes precedence over its type's.
        let initial = match &p.initial_value {
            Some(v) => Some(super::criteria::initial(
                &vt,
                super::xtype::InitialValue::Text(v),
                &format!("parameter {}", qname(pkey)),
                ValueRules {
                    leap: &self.leap,
                    resolve: &self.resolve,
                },
            )?),
            None => vt.initial.clone(),
        };
        Ok((vt, initial))
    }

    /// Gives the readings that place entries located from the next entry.
    ///
    /// # Returns
    ///
    /// The readings of `overlap` and `next-self-sized` that
    /// [`Compiler::next_seek`] takes.
    pub(crate) fn next_rules(&self) -> NextRules {
        NextRules {
            ahead: self.resolve.is("overlap", "runtime-error"),
            after: self.resolve.is("next-self-sized", "after-previous"),
        }
    }

    /// Places the entries with nextEntry locations before an entry, now
    /// that the entry is compiled: each ends its location's distance
    /// before the start of the entry after it. A chain of them is placed
    /// back from the first entry after it that is placed otherwise. Where
    /// the entry has an IncludeCondition, the entry located from it waits
    /// for the next entry without one, and counts from the nearest of
    /// them that the packet holds: an entry left out is "as if the entry
    /// does not exist" (the XTCE schema's annotation of SequenceEntryType's
    /// IncludeCondition, xtce-1.2.xsd line 652 and xtce-1.3.xsd line 689;
    /// the user's ruling, 2026-12-30, that this settles it).
    ///
    /// # Arguments
    ///
    /// * `items`  - The items so far; the NextSeeks at their end, if any,
    ///              are replaced, removed or left for an entry after.
    /// * `out`    - The entry's items, its place first; adjusted.
    /// * `where_` - What they belong to, for error messages.
    /// * `rules`  - The readings that place them.
    /// * `cond`   - The entry's IncludeCondition's criteria, if it has
    ///              one.
    /// * `recs`   - The records of the model.
    ///
    /// # Errors
    ///
    /// Invalid, if the entry after one located from it has no fixed
    /// address of its own (660.1-G-2 5.3.2.2.5); Unsupported, if an
    /// entry's size depends on IncludeConditions or transformed data and
    /// only decoding it tells its size, it is an IndirectParameterRefEntry
    /// located from its container's end, or, as `skip_absent` and
    /// `place_after_skipped` say, where it counts from an entry with an
    /// IncludeCondition in a way tcs-xtce doesn't yet place.
    pub(crate) fn next_seek(
        items: &mut Vec<Item>,
        out: &mut Vec<Item>,
        where_: &str,
        rules: NextRules,
        cond: Option<&[Term]>,
        recs: &Records,
    ) -> Result<()> {
        let is_next = |i: &Item| matches!(i, Item::NextSeek(_));
        if let Some(Item::Cond(c)) = items.last_mut() {
            if c.alt == Alt::Entry && c.items.first().is_some_and(is_next) {
                // The entry before it has an IncludeCondition and is
                // located from this one: placed inside its condition.
                return Self::place_conditional(
                    items, out, where_, rules, cond, recs,
                );
            }
        }
        let Some(last) = items.iter().rposition(is_next) else {
            return Ok(());
        };
        let skipping = matches!(&items[last],
            Item::NextSeek(ns) if !ns.skipped.is_empty());
        if out.first().is_some_and(is_next) {
            if skipping {
                return unsupported(format!(
                    "{where_}: an entry located from the next entry, after \
                     which the next entry without an IncludeCondition is \
                     located from the next entry too: tcs-xtce doesn't yet \
                     place an entry that counts from an entry with an \
                     IncludeCondition unless the next entry without one is \
                     at a fixed address (see Limitations)"
                ));
            }
            // Located from the entry after it too: placed with it.
            return Ok(());
        }
        if let Some(c) = cond {
            return Self::skip_absent(items, last, out, c, where_, recs);
        }
        if skipping {
            return Self::place_after_skipped(
                items, last, out, where_, rules, recs,
            );
        }
        // The entries placed so far after the one being placed, before
        // `out`.
        let mut tail: Vec<Item> = Vec::new();
        while let Some(at) = items.iter().rposition(is_next) {
            let next = if tail.is_empty() {
                &mut *out
            } else {
                &mut tail
            };
            Self::place_before(
                items,
                at,
                next,
                where_,
                rules.ahead,
                rules.after,
                false,
                recs,
            )?;
            if !items.iter().any(is_next) {
                break;
            }
            let mut t = items.split_off(at);
            t.append(&mut tail);
            tail = t;
        }
        items.append(&mut tail);
        Ok(())
    }

    /// Keeps the entry located from the next entry, the NextSeek at `at`,
    /// waiting for the next entry without an IncludeCondition, noting the
    /// one with one, `out`, that it counts from when that is there.
    ///
    /// # Arguments
    ///
    /// * `items`    - The items so far, the NextSeek at `at`.
    /// * `at`       - Where the NextSeek is.
    /// * `out`      - The items of the entry with an IncludeCondition,
    ///                its place first.
    /// * `criteria` - Its IncludeCondition's criteria.
    /// * `where_`   - What they belong to, for error messages.
    /// * `recs`     - The records of the model.
    ///
    /// # Errors
    ///
    /// Unsupported, not yet placed by tcs-xtce (see the manual's
    /// Limitations): if more than one entry in a row is located from the
    /// next entry, if the entry isn't placed a fixed number of bits from
    /// its container's start, or if its criteria read a value of the
    /// entry located from it, which is placed before they can be tested.
    fn skip_absent(
        items: &mut [Item],
        at: usize,
        out: &[Item],
        criteria: &[Term],
        where_: &str,
        recs: &Records,
    ) -> Result<()> {
        let nexts = items
            .iter()
            .filter(|i| matches!(i, Item::NextSeek(_)))
            .count();
        let name = entry_name(out, recs);
        if nexts > 1 {
            return unsupported(format!(
                "{where_}: entries in a row located from the next entry, \
                 before {name}, which has an IncludeCondition: tcs-xtce \
                 doesn't yet place more than one entry from the next entry \
                 where the next entry may be left out (see Limitations)"
            ));
        }
        let Some((mark, offset)) = fixed_place(out) else {
            return unsupported(format!(
                "{where_}: an entry located from the next entry, {name}, \
                 which has an IncludeCondition and isn't placed a fixed \
                 number of bits from its container's start: where an \
                 entry may be left out, tcs-xtce doesn't yet count from it \
                 unless it is placed so (see Limitations)"
            ));
        };
        if reads_any(criteria, &items[at..], recs) {
            return unsupported(format!(
                "{where_}: the IncludeCondition of {name} reads a value of \
                 the entry located from it, which is placed by whether \
                 {name} is there, before that value is read: tcs-xtce \
                 doesn't yet place such an entry (see Limitations)"
            ));
        }
        let Item::NextSeek(ns) = &mut items[at] else {
            unreachable!("a NextSeek");
        };
        ns.skipped.push(Skipped {
            criteria: criteria.to_vec(),
            mark,
            offset,
            name,
        });
        Ok(())
    }

    /// Places the entry located from the next entry, the NextSeek at `at`,
    /// counting from the next entry the packet holds: before
    /// the next entry without an IncludeCondition, `next`, and back from
    /// the nearest entry between them with one that is there: a
    /// DiscreteLookupList of their criteria, nearest first, gives the
    /// bits back from `next` to that entry, or none.
    ///
    /// # Arguments
    ///
    /// * `items`  - The items so far: the NextSeek at `at`, its entry's
    ///              items, then the Conds of the entries it skipped.
    /// * `at`     - Where the NextSeek is.
    /// * `next`   - The next entry's items, its place first.
    /// * `where_` - What they belong to, for error messages.
    /// * `rules`  - The readings that place them.
    /// * `recs`   - The records of the model.
    ///
    /// # Errors
    ///
    /// Unsupported, not yet placed by tcs-xtce (see the manual's
    /// Limitations): if `next` isn't placed a fixed number of bits from
    /// the same Mark as the entries skipped, at or after them, or if the
    /// entry's size only decoding it tells; otherwise as `place_before`.
    fn place_after_skipped(
        items: &mut Vec<Item>,
        at: usize,
        next: &mut Vec<Item>,
        where_: &str,
        rules: NextRules,
        recs: &Records,
    ) -> Result<()> {
        let Item::NextSeek(ns) = &mut items[at] else {
            unreachable!("a NextSeek");
        };
        let skipped = std::mem::take(&mut ns.skipped);
        let name = entry_name(next, recs);
        let limit = |why: &str| {
            unsupported(format!(
                "{where_}: an entry located from the next entry, which \
                 counts from {name} where {} left out, {why} (see \
                 Limitations)",
                skipped
                    .iter()
                    .map(|s| s.name.as_str())
                    .collect::<Vec<_>>()
                    .join(" and ")
                    + if skipped.len() > 1 { " are" } else { " is" }
            ))
        };
        let Some((mark, offset)) = fixed_place(next) else {
            return limit(
                "which tcs-xtce doesn't yet place unless that entry is \
                 placed a fixed number of bits from its container's start",
            );
        };
        let mut lookup = Vec::new();
        for s in &skipped {
            if s.mark != mark || s.offset > offset {
                return limit(&format!(
                    "which tcs-xtce doesn't yet place unless {} is placed \
                     before it, from the same container's start",
                    s.name
                ));
            }
            lookup.push((s.criteria.clone(), offset - s.offset));
        }
        // The Conds of the entries skipped, the last of `items`.
        let n = skipped.len();
        if items.len() < at + 1 + n
            || !items[items.len() - n..]
                .iter()
                .all(|i| matches!(i, Item::Cond(_)))
        {
            return limit("which tcs-xtce can't find them to place it by");
        }
        let mut conds = items.split_off(items.len() - n);
        Self::place_before(
            items,
            at,
            next,
            where_,
            rules.ahead,
            rules.after,
            false,
            recs,
        )?;
        let Item::Seek(s) = &mut items[at] else {
            return limit(
                "as its size only decoding it tells, which tcs-xtce doesn't \
                 yet place so",
            );
        };
        let max = lookup.iter().map(|l| l.1).max().unwrap_or(0);
        s.dists.push(DynSize {
            name: "the entries with an IncludeCondition after it".into(),
            lookup: Some(lookup),
            default: 0,
            max,
            ..DynSize::default()
        });
        // Where it is depends on the packet: it may not start before the
        // entry before it ends.
        s.ahead = true;
        items.append(&mut conds);
        Ok(())
    }

    /// Places an entry that has an IncludeCondition and a nextEntry
    /// location, the last of `items`, before the entry after it, `out`.
    /// When the condition holds it is placed as it would be without one;
    /// when it doesn't, the entry isn't there, and the entry after it is
    /// placed as though it weren't: what the entry puts before the one
    /// after it, a gap of its location's distance, goes inside its
    /// condition, and the entry after it keeps its own place.
    ///
    /// # Arguments
    ///
    /// * `items`  - The items so far, the entry's Cond last, its NextSeek
    ///              first in it; the NextSeek is replaced or removed.
    /// * `out`    - The entry after it's items, its place first; adjusted.
    /// * `where_` - What they belong to, for error messages.
    /// * `rules`  - The readings that place them.
    /// * `cond`   - The entry after it's IncludeCondition's criteria, if
    ///              it has one.
    /// * `recs`   - The records of the model.
    ///
    /// # Errors
    ///
    /// Unsupported, if the entry after it is located from the next entry
    /// too, or an entry before it is located from it: where each is then
    /// depends on the condition; if the entry after it has an
    /// IncludeCondition too, which tcs-xtce doesn't yet place (see the
    /// manual's Limitations); otherwise as `place_before`.
    fn place_conditional(
        items: &mut [Item],
        out: &mut Vec<Item>,
        where_: &str,
        rules: NextRules,
        cond: Option<&[Term]>,
        recs: &Records,
    ) -> Result<()> {
        let is_next = |i: &Item| matches!(i, Item::NextSeek(_));
        let (last, before) = items.split_last_mut().expect("a Cond");
        if out.first().is_some_and(is_next) || before.iter().any(is_next) {
            return unsupported(format!(
                "{where_}: entries located from the next entry, one of \
                 them with an IncludeCondition, in a chain of two or more, \
                 so that where the others are depends on whether it is \
                 there: locate all but one of them another way"
            ));
        }
        let Item::Cond(c) = last else {
            unreachable!("a Cond");
        };
        if cond.is_some() {
            return unsupported(format!(
                "{where_}: an entry with an IncludeCondition, {}, located \
                 from the next entry, {}, which has one too: tcs-xtce \
                 doesn't yet place an entry with an IncludeCondition from \
                 one that may be left out (see Limitations)",
                entry_name(&c.items, recs),
                entry_name(out, recs)
            ));
        }
        Self::place_before(
            &mut c.items,
            0,
            out,
            where_,
            rules.ahead,
            rules.after,
            true,
            recs,
        )
    }

    /// Places an entry with a nextEntry location, at `at`, before the
    /// entry after it, `next`: when that is placed from its container's
    /// start or end, this one goes back from there by its size, a fixed
    /// one or one that values decoded before it give (undefined 55, as
    /// the Green Book allows "a known fixed size or range"), and the
    /// distance. An entry after it with no fixed address, one that
    /// follows on from the entries before it, gives nothing to count
    /// back from, and is refused (660.1-G-2 5.3.2.2.5). One whose size
    /// only decoding it tells is read after the entry before it, if
    /// `after`, and must end by then.
    ///
    /// # Arguments
    ///
    /// * `items`  - The items so far; the NextSeek at `at` is replaced or
    ///              removed, and the entry's items follow it.
    /// * `at`     - Where the NextSeek is.
    /// * `next`   - The items of the entry after it, its place first;
    ///              adjusted.
    /// * `where_` - What they belong to, for error messages.
    /// * `ahead`  - Whether a place before the current one fails.
    /// * `after`  - Whether `--resolve-open next-self-sized:after-previous`
    ///              is given.
    /// * `own`    - Whether the entry has an IncludeCondition, and `items`
    ///              are its condition's: a gap it leaves before the entry
    ///              after it then goes after its own items, so that the
    ///              entry after it keeps its place when it isn't there.
    /// * `recs`   - The records of the model.
    ///
    /// # Errors
    ///
    /// Invalid, if the entry after it has no fixed address of its own;
    /// Unsupported, if the entry's size depends on IncludeConditions or
    /// transformed data, only decoding it tells its size and `after`
    /// isn't given, it is located from the end of its container and the
    /// entry before it has an IncludeCondition, or it is an
    /// IndirectParameterRefEntry located from its container's end.
    #[allow(clippy::too_many_arguments)] // a step of next_seek's
    fn place_before(
        items: &mut Vec<Item>,
        at: usize,
        next: &mut Vec<Item>,
        where_: &str,
        ahead: bool,
        after: bool,
        own: bool,
        recs: &Records,
    ) -> Result<()> {
        let Item::NextSeek(ns) = &items[at] else {
            unreachable!("a NextSeek");
        };
        let k = match &ns.first_copy {
            Some(fc) => first_copy_distance(
                &ns.offset,
                fc,
                &items[at + 1..],
                where_,
                recs,
            )?,
            None => ns.offset.clone(),
        };
        let (k_bits, k_dyn) = match &k {
            Count::Int(n) => (*n, None),
            Count::Dyn(d) => (0, Some((**d).clone())),
        };
        // The gap before the entry after it, when this one is read where
        // it is.
        let gap = |ahead: bool| match &k {
            Count::Int(0) => None,
            k => {
                let mut s = Seek::new(None, k.clone());
                s.ahead = ahead;
                Some(Item::Seek(Box::new(s)))
            }
        };
        let placed = |i: &Item| match i {
            Item::Seek(s) => s.from_start.is_some(),
            Item::TailSeek(_) => true,
            _ => false,
        };
        if matches!(next.first(),
            Some(Item::Cond(c)) if c.items.first().is_some_and(placed))
        {
            return unsupported(format!(
                "{where_}: an entry located from the next entry, an \
                 IndirectParameterRefEntry located from its container's \
                 end, which is placed in a different place for each \
                 parameter it may name"
            ));
        }
        if !next.first().is_some_and(placed) {
            // The entry after it follows on from the entry before it, or
            // from this one: it has no fixed address for this one to
            // count back from, which 660.1-G-2 5.3.2.2.5 (p. 5-5)
            // requires of a nextEntry location (the user's decision
            // Q215, 2026-12-22; no option).
            return invalid(format!(
                "{where_}: an entry located from the next entry \
                 (referenceLocation=\"nextEntry\"), where the next entry \
                 has no fixed address of its own: it follows on from the \
                 entries before it, so the distance has nothing fixed to \
                 count back from. CCSDS 660.1-G-2, 5.3.2.2.5, says a \
                 nextEntry location must be used with a fixed address. \
                 Locate the next entry from its container's start or end \
                 (containerStart or containerEnd), or give this entry \
                 another location"
            ));
        }
        let tail = matches!(next.first(), Some(Item::TailSeek(_)));
        if tail && own {
            return unsupported(format!(
                "{where_}: an entry with an IncludeCondition, located from \
                 the next entry, which is located from the end of its \
                 container: tcs-xtce places only one entry, and those \
                 located from it, from a container's end (see Limitations)"
            ));
        }
        let (bits, spans, dists) = match back_size(&items[at + 1..], recs) {
            BackSize::Known(b, s, d) => (b, s, d),
            BackSize::Varies => {
                return unsupported(format!(
                    "{where_}: an entry located from the next entry, an \
                     included container or segment whose size varies with \
                     IncludeConditions or transformed data, which tcs-xtce \
                     can't work out before reading it (see Limitations)"
                ))
            }
            BackSize::Choices(choices) => {
                let varies: Vec<&str> = choices
                    .iter()
                    .filter(|(_, b)| b.is_none())
                    .map(|(p, _)| p.as_str())
                    .collect();
                return unsupported(format!(
                    "{where_}: an IndirectParameterRefEntry located from the \
                     next entry, which can choose {}, whose size isn't \
                     fixed, so that where it starts can't be worked out \
                     before reading it; tcs-xtce places such an entry from \
                     the next one only when each parameter it can choose \
                     has a fixed size (see Limitations): give it another \
                     location",
                    varies.join(", ")
                ));
            }
            BackSize::SelfSized(name) if !after => {
                return unsupported(format!(
                    "{where_}: an entry located from the next entry for \
                     {name}, whose size only decoding it tells, so that its \
                     start can't be found from its end (\x02--resolve-open \
                     next-self-sized:after-previous reads it after the entry \
                     before it)"
                ));
            }
            BackSize::SelfSized(_) => {
                // Read where it is, the distance's bits of space after it,
                // and the entry after it no earlier than that.
                items.remove(at);
                match next.first_mut() {
                    Some(Item::Seek(s)) => s.ahead = true,
                    Some(Item::TailSeek(t)) => t.ahead = true,
                    _ => {}
                }
                if own {
                    items.extend(gap(true));
                } else {
                    next.splice(0..0, gap(true));
                }
                return Ok(());
            }
        };
        let varies = !spans.is_empty() || !dists.is_empty() || k_dyn.is_some();
        // A distance a value gives is never negative: one that would be
        // fails with BadSize.
        let not_back = k_dyn.is_some() || k_bits >= 0;
        items[at] = match &mut next[0] {
            Item::Seek(s) => {
                let mut back = (**s).clone();
                match &mut back.offset {
                    Count::Int(o) => *o -= k_bits + bits,
                    Count::Dyn(_) => back.back += k_bits + bits,
                }
                back.spans.extend(spans);
                back.dists.extend(dists);
                back.dists.extend(k_dyn);
                back.ahead = s.ahead || varies;
                // Where values place it, the entry after it, which
                // starts no earlier than this one ends, needn't be
                // checked for overlap against it (the user's decision
                // Q-200-1, 2026-12-30).
                back.before_next = varies && not_back;
                Item::Seek(Box::new(back))
            }
            Item::TailSeek(t) => {
                let mut back = (**t).clone();
                back.back += k_bits + bits;
                back.spans.extend(spans);
                back.dists.extend(dists);
                back.dists.extend(k_dyn);
                // A place a value moves fails with BadPosition where it
                // is before the position, as a Seek's does: overlap
                // doesn't cover it (the user's decision Q-333-1,
                // 2026-12-27).
                back.ahead = t.ahead || varies;
                Item::TailSeek(Box::new(back))
            }
            _ => unreachable!("a place"),
        };
        if tail {
            // The entry after it follows it, the distance on. A distance
            // a value gives never goes back, as one that would fails with
            // BadSize: overlap doesn't cover it (the user's decision
            // Q-200-1, 2026-12-30), and checking that it goes ahead
            // changes nothing at run time.
            next.splice(0..1, gap(ahead || matches!(k, Count::Dyn(_))));
        }
        Ok(())
    }

    /// Rejects a nextEntry location left with no entry after it to be
    /// placed from, such as one on the last entry of its entry list.
    ///
    /// # Arguments
    ///
    /// * `items`  - The items compiled from the list.
    /// * `where_` - What they belong to, for error messages.
    /// * `recs`   - The records of the model.
    ///
    /// # Errors
    ///
    /// Invalid, if there is a NextSeek among them: an issue in the
    /// document, as there is no next entry to locate it from.
    pub(crate) fn no_next(
        items: &[Item],
        where_: &str,
        recs: &Records,
    ) -> Result<()> {
        if crate::model::walk(items, true, recs)
            .iter()
            .any(|i| matches!(i, Item::NextSeek(_)))
        {
            return invalid(format!(
                "{where_}: an entry located from the next entry, without one \
                 after it in its entry list and condition, which is an issue \
                 in the document: give it another location, or put an entry \
                 after it"
            ));
        }
        Ok(())
    }
}

/// The readings that place entries located from the next entry.
#[derive(Debug, Clone, Copy)]
pub(crate) struct NextRules {
    /// Whether a place before the current one fails, as with
    /// `--resolve-open overlap:runtime-error`.
    pub ahead: bool,
    /// Whether an entry whose size only decoding it tells is read after
    /// the entry before it, as with `--resolve-open
    /// next-self-sized:after-previous`.
    pub after: bool,
}

/// Names an entry by the qualified name of the first value among its
/// items, for messages.
///
/// # Arguments
///
/// * `items` - The entry's items.
/// * `recs`  - The records of the model.
///
/// # Returns
///
/// The value's parameter or argument, or `the entry` if it has none.
fn entry_name(items: &[Item], recs: &Records) -> String {
    crate::model::walk(items, true, recs)
        .iter()
        .find_map(|i| match i {
            Item::Value(v) => Some(v.local.get(recs).key.clone()),
            _ => None,
        })
        .unwrap_or_else(|| "the entry".into())
}

/// Says whether criteria read a value that items hold.
///
/// # Arguments
///
/// * `terms` - The criteria.
/// * `items` - The items.
/// * `recs`  - The records of the model.
///
/// # Returns
///
/// True if a term reads one of the items' values or segments.
fn reads_any(terms: &[Term], items: &[Item], recs: &Records) -> bool {
    let held: Vec<Shared<Local>> = crate::model::walk(items, true, recs)
        .iter()
        .filter_map(|i| match i {
            Item::Value(v) => Some(v.local),
            Item::Segment(g) => Some(g.get(recs).local),
            _ => None,
        })
        .collect();
    terms
        .iter()
        .flat_map(|t| t.locals(recs))
        .any(|l| held.iter().any(|h| h.same(&l)))
}

/// Gives where an entry is placed, if a fixed number of bits from a
/// Mark.
///
/// # Arguments
///
/// * `items` - The entry's items, its place first.
///
/// # Returns
///
/// The Mark and the bits, or `None`.
fn fixed_place(items: &[Item]) -> Option<(i64, i64)> {
    match items.first() {
        Some(Item::Seek(s)) if s.back == 0 && !s.varies() => {
            match (s.from_start, &s.offset) {
                (Some(m), Count::Int(o)) => Some((m, *o)),
                _ => None,
            }
        }
        _ => None,
    }
}

/// Gives the distance from the end of the last copy of a repeated entry
/// to the start of the entry after it, where `--resolve-open
/// repeat-back-location:first-copy` reads its nextEntry location as the
/// distance from the end of its first copy (undefined 177): the copies
/// after the first, and the gaps before them, lie within that distance.
///
/// # Arguments
///
/// * `offset` - The location's distance, from the first copy's end.
/// * `fc`     - The entry's copies.
/// * `items`  - The entry's items.
/// * `where_` - What they belong to, for error messages.
/// * `recs`   - The records of the model.
///
/// # Returns
///
/// The distance from the last copy's end, in bits.
///
/// # Errors
///
/// Unsupported, if the count of copies, the gap between them, a copy's
/// size or the distance varies, which tcs-xtce doesn't support yet under
/// this reading; or if the copies after the first take more than the
/// distance, which would put them over the entry after it.
fn first_copy_distance(
    offset: &Count,
    fc: &FirstCopy,
    items: &[Item],
    where_: &str,
    recs: &Records,
) -> Result<Count> {
    let fixed = match (offset, &fc.count, &fc.gap, back_size(items, recs)) {
        (
            Count::Int(k),
            Count::Int(n),
            Count::Int(g),
            BackSize::Known(b, spans, dists),
        ) if spans.is_empty() && dists.is_empty() => Some((*k, *n, *g, b)),
        _ => None,
    };
    let Some((k, n, g, total)) = fixed else {
        return unsupported(format!(
            "{where_}: an entry with a RepeatEntry located from the next \
             entry, under \x02--resolve-open repeat-back-location:first-copy, \
             whose count of copies, gap between copies, copy size or \
             distance from the next entry a value gives, which tcs-xtce \
             doesn't support yet under that reading (undefined 177): give \
             them as fixed values, or give \x01--resolve-open \
             repeat-back-location:last-copy"
        ));
    };
    // The run takes n copies and the n - 1 gaps between them.
    let rest = total - (total - (n - 1) * g) / n;
    if rest > k {
        return unsupported(format!(
            "{where_}: an entry with a RepeatEntry located {k} bits before \
             the next entry, whose copies after the first take {rest} bits \
             with the gaps between them, so that under \x02--resolve-open \
             repeat-back-location:first-copy they would lie over the next \
             entry (undefined 177); locate it at least {rest} bits before \
             the next entry, or give \x01--resolve-open \
             repeat-back-location:last-copy"
        ));
    }
    Ok(Count::Int(k - rest))
}

/// What an entry located from the next entry takes, worked out before it
/// is read, so that it can be placed back from the entry after it.
#[derive(Debug)]
enum BackSize {
    /// Fixed bits, the bits of spans and sizes that values decoded before
    /// it give.
    Known(i64, Vec<Span>, Vec<DynSize>),
    /// Only decoding it tells its size: the value whose size that is.
    SelfSized(String),
    /// An IndirectParameterRefEntry with a choice whose size isn't
    /// fixed: each choice's parameter and its fixed bits, or `None`
    /// where its size isn't fixed.
    Choices(Vec<(String, Option<i64>)>),
    /// IncludeConditions or transformed data vary it.
    Varies,
}

/// Works out what an entry takes before it is read: the bits all its
/// items take, an included container's SizeInBits padding too, from the
/// values decoded before it (undefined 55).
///
/// # Arguments
///
/// * `items` - The entry's items.
/// * `recs`  - The records of the model.
///
/// # Returns
///
/// What it takes. No Mark has id -1, so a Seek in the items from a Mark
/// outside them makes the size one that varies.
fn back_size(items: &[Item], recs: &Records) -> BackSize {
    if let Some((bits, _)) = static_end(items, -1, recs) {
        return BackSize::Known(bits, Vec::new(), Vec::new());
    }
    let own: Vec<Shared<Local>> = crate::model::walk(items, true, recs)
        .iter()
        .filter_map(|i| match i {
            Item::Value(v) => Some(v.local),
            _ => None,
        })
        .collect();
    // A size that a value of the entry itself gives only decoding it
    // tells.
    let is_own = |l: &Shared<Local>| own.iter().any(|x| x.same(l));
    let given_inside = |d: &DynSize| {
        d.parts().iter().any(|p| {
            p.local.is_some_and(|l| is_own(&l))
                || p.lookup.iter().flatten().any(|(ts, _)| {
                    ts.iter().any(|t| t.locals(recs).iter().any(is_own))
                })
        })
    };
    let checks = |its: &[Item]| {
        its.iter().all(|i| {
            matches!(i, Item::Require(_) | Item::Verify(_) | Item::Mark(_))
        })
    };
    // An included container whose SizeInBits a value gives takes that
    // many bits, whatever its entries take, unless they may run past it
    // (size-overrun:entries-win), when it takes at least that many.
    if let Some(Item::Mark(m)) = items.first() {
        let exact = |f: &Fill| f.start == m.id && f.fit == Fit::Exact;
        let fill = items
            .iter()
            .rposition(|i| matches!(i, Item::Fill(f) if exact(f)));
        if let Some(f) = fill.filter(|f| checks(&items[f + 1..])) {
            let Item::Fill(f) = &items[f] else {
                unreachable!("a Fill");
            };
            return match &f.size {
                Count::Int(n) => BackSize::Known(*n, Vec::new(), Vec::new()),
                Count::Dyn(d) if given_inside(d) => {
                    BackSize::SelfSized(f.container.clone())
                }
                Count::Dyn(d) => {
                    BackSize::Known(0, Vec::new(), vec![(**d).clone()])
                }
            };
        }
    }
    let (mut bits, mut spans, mut dists) = (0, Vec::new(), Vec::new());
    // An IndirectParameterRefEntry takes the bits of the parameter it
    // chooses, which the selector, read before it, names: each choice's
    // criteria, its parameter and its fixed bits, or `None` where its
    // size isn't fixed.
    let mut selector = String::new();
    let choices: Vec<(&Vec<Term>, String, Option<i64>)> = items
        .iter()
        .filter_map(|it| match it {
            Item::Cond(c) => match &c.alt {
                // One that can't be read here fails decoding when it is
                // chosen, and takes no bits.
                Alt::Parameter { .. } if checks(&c.items) => None,
                Alt::Parameter {
                    parameter,
                    selector: sel,
                } => {
                    selector.clone_from(sel);
                    let b = match back_size(&c.items, recs) {
                        BackSize::Known(b, s, d)
                            if s.is_empty() && d.is_empty() =>
                        {
                            Some(b)
                        }
                        _ => None,
                    };
                    Some((&c.criteria, parameter.clone(), b))
                }
                _ => None,
            },
            _ => None,
        })
        .collect();
    let sizes: Option<Vec<i64>> = choices.iter().map(|c| c.2).collect();
    let Some(sizes) = sizes else {
        return BackSize::Choices(
            choices.into_iter().map(|(_, p, b)| (p, b)).collect(),
        );
    };
    if sizes.iter().all(|b| Some(b) == sizes.first()) {
        // One fixed size, whichever it chooses.
        bits += sizes.first().copied().unwrap_or(0);
    } else {
        // Sizes that differ: the chosen one's, which a lookup on the
        // choices' criteria gives once the selector is read, as a size a
        // value gives is (undefined 55). A selector that names none of
        // them, or a parameter that can't be read here, takes no bits:
        // it fails just after the entry is placed.
        dists.push(DynSize {
            name: format!("the size of the parameter {selector} names"),
            lookup: Some(
                choices
                    .iter()
                    .zip(&sizes)
                    .map(|((crit, _, _), b)| ((*crit).clone(), *b))
                    .collect(),
            ),
            max: sizes.iter().copied().max().unwrap_or(0),
            ..DynSize::default()
        });
    }
    for it in items {
        match it {
            Item::Mark(_) | Item::Require(_) | Item::Verify(_) => {}
            Item::Cond(c) if matches!(c.alt, Alt::Parameter { .. }) => {}
            Item::Pad(p) => bits += p.bits,
            Item::Fixed(f) if !f.varies() => bits += f.bits,
            Item::Segment(g) => bits += g.get(recs).bits,
            // Its bits are its segments'.
            Item::Value(v) if v.assembled != 0 => {}
            Item::Value(v) => {
                let l = v.local.get(recs);
                let vt = l.vt();
                if let Some(b) = super::layout::fixed_bits(vt) {
                    bits += b;
                    continue;
                }
                match span_of(vt) {
                    Some(sp) if !sp.dyns().into_iter().any(given_inside) => {
                        spans.push(sp)
                    }
                    _ => return BackSize::SelfSized(l.name.clone()),
                }
            }
            Item::Seek(s)
                if s.from_start.is_none() && s.back == 0 && !s.varies() =>
            {
                if let Count::Int(o) = s.offset {
                    bits += o;
                }
            }
            Item::Seek(s)
                if s.from_start.is_none()
                    && s.back == 0
                    && s.spans.is_empty()
                    && s.dists.is_empty() =>
            {
                let Count::Dyn(d) = &s.offset else {
                    unreachable!("an offset that varies");
                };
                if given_inside(d) {
                    return BackSize::SelfSized(d.name.clone());
                }
                dists.push((**d).clone());
            }
            _ => return BackSize::Varies,
        }
    }
    BackSize::Known(bits, spans, dists)
}

/// A RepeatEntry: its Count and Offset.
#[derive(Debug, Clone, Copy)]
pub(crate) struct RepeatRef<'b> {
    /// The Count.
    pub(crate) count: IntValueRef<'b>,
    /// The Offset, if given.
    pub(crate) offset: Option<IntValueRef<'b>>,
}

impl<'b> RepeatRef<'b> {
    /// Views a parameter entry's RepeatEntry.
    ///
    /// # Arguments
    ///
    /// * `r` - The RepeatEntry, if any.
    ///
    /// # Returns
    ///
    /// The view, if there is one.
    pub(crate) fn of(r: Option<&'b x::RepeatType>) -> Option<Self> {
        r.map(|r| RepeatRef {
            count: IntValueRef::P(&r.count),
            offset: r.offset.as_ref().map(IntValueRef::P),
        })
    }

    /// Views a command entry's RepeatEntry.
    ///
    /// # Arguments
    ///
    /// * `r` - The RepeatEntry, if any.
    ///
    /// # Returns
    ///
    /// The view, if there is one.
    pub(crate) fn arg(r: Option<&'b x::ArgumentRepeatType>) -> Option<Self> {
        r.map(|r| RepeatRef {
            count: IntValueRef::A(&r.count),
            offset: r.offset.as_ref().map(IntValueRef::A),
        })
    }
}

/// Refuses a size or count from a checksum field: encoding needs the size
/// before it can compute the check, which covers the sized data, so
/// neither can come first; a limit of tcs-xtce, not an issue in XTCE.
///
/// # Arguments
///
/// * `where_` - What it sizes, for the message.
/// * `name`   - The checksum field.
///
/// # Returns
///
/// Never.
///
/// # Errors
///
/// Always Unsupported, naming the cycle.
pub(crate) fn checksum_size<T>(where_: &str, name: &str) -> Result<T> {
    unsupported(format!(
        "{where_}: size or count from checksum field {name}, a cycle: \
         encoding needs the size to lay out the data, and the data to \
         compute the checksum the size would come from; size it from \
         another value"
    ))
}

/// Gives the whole numbers a float's value lies between, for the largest
/// size it can give.
///
/// # Arguments
///
/// * `vt` - The float's type.
///
/// # Returns
///
/// Its ValidRange, widened to whole numbers, when it has one range with
/// both bounds; else the range of a 64-bit integer.
fn float_bounds(vt: &VType) -> (BigInt, BigInt) {
    let f = |n: &Option<crate::model::Num>| {
        n.as_ref().map(|x| x.as_f64()).filter(|x| x.is_finite())
    };
    let wide = (BigInt::from(i64::MIN), BigInt::from(i64::MAX));
    let [b] = vt.valid.as_slice() else {
        return wide;
    };
    match (f(&b.lo), f(&b.hi)) {
        (Some(lo), Some(hi)) if b.inside => (
            num_traits::FromPrimitive::from_f64(lo.floor()).unwrap_or(wide.0),
            num_traits::FromPrimitive::from_f64(hi.ceil()).unwrap_or(wide.1),
        ),
        _ => wide,
    }
}
