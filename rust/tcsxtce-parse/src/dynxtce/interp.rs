//! The interpreter: decodes and encodes a packet by running its node's
//! items, as the code tcs-xtce generates for Rust runs them, through the
//! same tcsxtce helpers with the same arguments, so that the two give
//! the same values and the same bytes.
//!
//! What it can run so far is checked before it runs anything:
//! [`unsupported`] names the first construct a node uses that it can't,
//! and nothing is decoded or encoded for such a node.

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::Arc;

use crate::buffer::Buffer;
use crate::compile::layout::most_overlay_bytes;
use crate::dump::Shared;
use crate::model::{
    and_text, copy_parts, walk, AggregateEnc, ArrayEnc, CalCase, Calibrator,
    Check, Choice, Cond, ConstantCheck, CopyBody, CopyField, Count, Criterion,
    DerivedPick, DynSize, Encoding, Expr, Fixed, Hook, Input, Item, Lit, Local,
    Member, Mission, Node, Num, Order, PathStep, RawInput, Records, Require,
    Spec, Term, Transform, TrialError, Unset, VType, TRIAL_ERROR,
};
use crate::packet::{
    self as pk, BitReader, BitWriter, ByteOrder, Charset, FloatFormat,
    IntEncoding, PacketError, StringSpec,
};
use num_traits::ToPrimitive;

/// The name the interpreter gives the runtime's helpers for a field: the
/// runtime takes only names fixed when it is compiled, so the
/// interpreter names the field in its own error instead.
const F: &str = "field";

use crate::dynxtce::funcs;
pub use crate::dynxtce::funcs::Algorithm;
use crate::dynxtce::Inputs;

/// The functions an application has supplied for a mission's
/// algorithms, by the name each has in the generated code; and the
/// mission's model, whose records what holds the table reads.
#[derive(Debug, Clone, Default)]
pub struct HookTable {
    /// The place of each hook, by its name in the generated code.
    index: Arc<HashMap<String, usize>>,
    /// Each hook's function, if it is set.
    fns: Vec<Option<Algorithm>>,
    /// The mission's model, shared by every table that holds it; `None`
    /// while the mission is made.
    model: Option<Arc<Mission>>,
}

/// The records of a mission that has none yet, while it is made.
static NO_RECORDS: Records = Records::EMPTY;

impl HookTable {
    /// Gives the function set for a hook.
    ///
    /// # Arguments
    ///
    /// * `h` - The hook.
    ///
    /// # Returns
    ///
    /// The function.
    ///
    /// # Errors
    ///
    /// NoAlgorithm, if none is set.
    pub(crate) fn get(&self, h: &Hook) -> pk::Result<&Algorithm> {
        self.index
            .get(h.ident.as_str())
            .and_then(|&i| self.fns[i].as_ref())
            .ok_or(PacketError::NoAlgorithm { name: F })
    }

    /// Copies the functions of another table of the same mission,
    /// without allocating.
    ///
    /// # Arguments
    ///
    /// * `o` - The other table.
    fn copy(&mut self, o: &HookTable) {
        if self.fns.len() == o.fns.len() {
            // Only those that differ, so that a decoding changes no
            // reference count that other threads share.
            for (d, f) in self.fns.iter_mut().zip(&o.fns) {
                let same = match (&*d, f) {
                    (Some(a), Some(b)) => a.same(b),
                    (None, None) => true,
                    _ => false,
                };
                if !same {
                    *d = f.clone();
                }
            }
            let same = match (&self.model, &o.model) {
                (Some(a), Some(b)) => Arc::ptr_eq(a, b),
                (None, None) => true,
                _ => false,
            };
            if !same {
                self.model = o.model.clone();
            }
        } else {
            *self = o.clone();
        }
    }

    /// Gives the records of the mission's model.
    ///
    /// # Returns
    ///
    /// The records, or none while the mission is made.
    #[inline]
    pub(crate) fn recs(&self) -> &Records {
        match &self.model {
            Some(m) => &m.recs,
            None => &NO_RECORDS,
        }
    }
}

/// A decoded value, as the interpreter holds it.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Val {
    /// An integer.
    Int(i128),
    /// An integer, or an enumeration's value, of more than 64 bits.
    Big(Box<crate::dynxtce::wide::WideInt>),
    /// The raw value of an integer encoding, to be written as it is: not
    /// calibrated, and checked against its encoding and, unless the store
    /// skips that check, its type's valid ranges (see
    /// `check_raw_valid`).
    RawInt(i128),
    /// The raw value of an integer encoding, to be written as it is, held
    /// in the room for an integer of more than 64 bits that setup made
    /// for the engineering value, so that setting a raw value and then an
    /// engineering value again allocates nothing: putting an engineering
    /// value into it makes it `Big` again, with the same room.
    RawBig(Box<crate::dynxtce::wide::WideInt>),
    /// The raw value of an unsigned 128-bit integer encoding, 2^127 or
    /// more, which `RawInt` can't hold, to be written as it is, for a
    /// value whose engineering value has no room for a wide integer, such
    /// as a float: held here so that setting it allocates nothing.
    RawU128(u128),
    /// The raw value of a float encoding, to be written as it is.
    RawFloat(f64),
    /// A float.
    Float(f64),
    /// An enumeration's value.
    Enum(i64),
    /// A boolean.
    Bool(bool),
    /// A string.
    Str(String),
    /// Binary data.
    Bytes(Vec<u8>),
    /// An aggregate's members, in order.
    Agg(Vec<Val>),
    /// An array's elements, and how many of them it holds: the storage
    /// past them is kept for a later array with more.
    Arr(Vec<Val>, usize),
    /// A member that a copy of a repeated container may lack, which an
    /// IncludeCondition holds: its storage, made with the copy's, and
    /// whether it holds a value.
    Maybe(Box<Val>, bool),
}

impl Val {
    /// Gives the value a member holds.
    ///
    /// # Returns
    ///
    /// The value itself, or for one a copy may lack, what it holds; `None`
    /// if it holds nothing.
    pub fn held(&self) -> Option<&Val> {
        match self {
            Val::Maybe(v, true) => Some(v),
            Val::Maybe(_, false) => None,
            v => Some(v),
        }
    }

    /// Gives the value a member holds, to change.
    ///
    /// # Returns
    ///
    /// As [`Val::held`] gives it.
    pub fn held_mut(&mut self) -> Option<&mut Val> {
        match self {
            Val::Maybe(v, true) => Some(v),
            Val::Maybe(_, false) => None,
            v => Some(v),
        }
    }
}

/// Why a packet couldn't be decoded or encoded: the runtime's error,
/// and the field or container it is about. It holds the field's number,
/// not a copy of its name, so that failing allocates nothing;
/// [`crate::dynxtce::Mission::field_name`] gives the name.
#[derive(Debug, Clone, PartialEq)]
pub struct CodecError {
    /// What went wrong, as the runtime says it.
    pub error: PacketError,
    /// The number of the field or container it is about, among the names
    /// its mission's plan holds.
    pub field: u32,
    /// The number of a second name it holds, among the same names: why
    /// an `Excluded`'s field is left out of the packet; [`NO_DETAIL`] for
    /// none.
    pub detail: u32,
}

/// The [`CodecError::detail`] of an error that holds no second name.
pub const NO_DETAIL: u32 = u32::MAX;

impl CodecError {
    /// Gives the kind of error, as `PacketError::kind` does.
    ///
    /// # Returns
    ///
    /// The kind, such as `BadLength`.
    pub fn kind(&self) -> &'static str {
        self.error.kind()
    }
}

/// A result of decoding or encoding.
pub type CodecResult<T> = std::result::Result<T, CodecError>;

/// What classifying a packet gives: the decoding, or what the packet
/// leads to that the interpreter can't run yet, by the number of its text
/// among the plan's names.
pub type Classified = std::result::Result<CodecResult<Decoded>, u32>;

/// Names the field of a runtime error, by its number in the plan.
///
/// # Arguments
///
/// * `plan`  - The plan, which numbers the names.
/// * `field` - The field or container.
///
/// # Returns
///
/// A function turning the runtime's error into the interpreter's.
fn at<'a>(
    plan: &'a Plan,
    field: &'a str,
) -> impl Fn(PacketError) -> CodecError + 'a {
    move |error| CodecError {
        error,
        field: plan.name_id(field),
        detail: NO_DETAIL,
    }
}

/// Names the field of a runtime error, by its number in the plan, and,
/// when the error is a custom algorithm's failure, the algorithm.
///
/// # Arguments
///
/// * `plan`  - The plan, which numbers the names.
/// * `field` - The field or container.
/// * `hook`  - The custom algorithm the call ran, or `None`.
///
/// # Returns
///
/// What makes the error.
fn at_hook<'a>(
    plan: &'a Plan,
    field: &'a str,
    hook: Option<Shared<Hook>>,
) -> impl Fn(PacketError) -> CodecError + 'a {
    move |error| {
        let detail = match (&error, hook) {
            (
                PacketError::ChecksumFailed { .. }
                | PacketError::CriterionFailed { .. },
                Some(h),
            ) => plan.hook_id(h.index()),
            _ => NO_DETAIL,
        };
        CodecError {
            error,
            field: plan.name_id(field),
            detail,
        }
    }
}

// --- what can be run ---------------------------------------------------

/// Defines a function that gives the runtime's plain function for a hook
/// of one kind: the application's, set for it, as `funcs` adapts it.
macro_rules! hook_fn {
    ($name:ident, $variant:ident, $ptr:ty, $ty:ty, $what:literal) => {
        #[doc = concat!("Gives the ", $what, ".")]
        ///
        /// # Arguments
        ///
        /// * `h`    - The hook, or `None` where the document gives only
        ///            the other way.
        /// * `vals` - The values of the packet, which carry the functions
        ///            set.
        ///
        /// # Returns
        ///
        /// The runtime's plain function, which calls the application's
        /// while what is returned lives, or `None` for none, which the
        /// runtime refuses as NotInvertible.
        ///
        /// # Errors
        ///
        /// NoAlgorithm, if the application hasn't set it, or has set one
        /// of another kind.
        fn $name(
            h: &Option<Shared<Hook>>,
            vals: &dyn Look,
        ) -> pk::Result<funcs::Adapted<$ptr, $ty>> {
            let Some(h) = h else {
                return Ok(funcs::$name(None));
            };
            match vals.hooks().get(&h.get(vals.recs()))? {
                Algorithm::$variant(f) => Ok(funcs::$name(Some(&f))),
                _ => Err(PacketError::NoAlgorithm { name: F }),
            }
        }
    };
}

hook_fn!(
    binary_from,
    BinaryFrom,
    pk::BinaryFromFn,
    funcs::BinaryFromFn,
    "decoding function of a transform"
);
hook_fn!(
    binary_to,
    BinaryTo,
    pk::BinaryToFn,
    funcs::BinaryToFn,
    "encoding function of a transform"
);
hook_fn!(
    time_from,
    TimeFrom,
    pk::TimeFromFn,
    funcs::TimeFromFn,
    "decoding function of a time"
);
hook_fn!(
    time_to,
    TimeTo,
    pk::TimeToFn,
    funcs::TimeToFn,
    "encoding function of a time"
);

/// Gives the application's function for a checksum's or a transform's
/// hook that is given its algorithm's inputs, when it has some.
///
/// # Arguments
///
/// * `h`    - The hook, or `None` where the document gives only the other
///            way.
/// * `vals` - The values of the packet, which carry the functions set.
///
/// # Returns
///
/// The hook and its function, or `None` for no hook or one without
/// inputs, which the runtime calls through an adapter.
///
/// # Errors
///
/// NoAlgorithm, if the application hasn't set it.
fn given<'v>(
    h: &Option<Shared<Hook>>,
    vals: &'v dyn Look,
) -> pk::Result<Option<(&'v Hook, &'v Algorithm)>> {
    let Some(h) = h else {
        return Ok(None);
    };
    let hk = h.get(vals.recs());
    if hk.inputs.is_empty() {
        return Ok(None);
    }
    Ok(Some((hk, vals.hooks().get(hk)?)))
}

/// Gives the closure that picks, from what the application set for a
/// hook, its function of one kind, for [`call_hook`]: the function, or
/// `None` for another kind.
///
/// A macro, as a generic function can't be given an enum variant to
/// match, and one function for each kind would repeat the match.
///
/// # Arguments
///
/// * `$kind` - The variant of [`Algorithm`], such as `BinaryFromIn`.
macro_rules! pick {
    ($kind:ident) => {
        |a| match a {
            Algorithm::$kind(g) => Some(g),
            _ => None,
        }
    };
}

/// Calls a checksum's or a transform's hook: the application's function
/// with this use's inputs when its algorithm has some, or the runtime's
/// call of its plain function otherwise.
///
/// # Arguments
///
/// * `h`      - The hook, or `None` where the document gives only the
///              other way, or the checksum isn't a custom one.
/// * `inputs` - This use's inputs, in the order of the hook's.
/// * `vals`   - The values of the packet, which carry the functions set
///              and which the inputs read.
/// * `cx`     - What the call works on, such as the reader, which is
///              given to whichever of `with` and `plain` is called.
/// * `pick`   - Gives the function of the kind the use calls, from what
///              the application set, or `None` for another kind.
/// * `with`   - Calls the function picked with the inputs.
/// * `plain`  - Finds the plain function, for an algorithm without
///              inputs, and calls it.
///
/// # Returns
///
/// What the call gives, inside what finding the function gives: the
/// outer result fails only where finding it does, as `plain` says, or
/// where the application hasn't set the function with inputs.
///
/// # Errors
///
/// NoAlgorithm, if the application hasn't set the function with inputs;
/// in the inner result, NoAlgorithm if it set one of another kind, and
/// what [`with_inputs`] and the call give.
fn call_hook<'v, C, G: ?Sized + 'v, T>(
    h: &Option<Shared<Hook>>,
    inputs: &[Input],
    vals: &'v dyn Look,
    cx: C,
    pick: impl FnOnce(&'v Algorithm) -> Option<&'v G>,
    with: impl FnOnce(C, &'v G, &Inputs<'_>) -> pk::Result<T>,
    plain: impl FnOnce(C) -> pk::Result<pk::Result<T>>,
) -> pk::Result<pk::Result<T>> {
    let (Some(hk), Some((_, alg))) = (h, given(h, vals)?) else {
        return plain(cx);
    };
    Ok(match pick(alg) {
        Some(g) => {
            with_inputs(hk, inputs, vals, |i| with(cx, g, i)).and_then(|x| x)
        }
        None => Err(PacketError::NoAlgorithm { name: F }),
    })
}

/// Calls a custom algorithm's function with its inputs, once each value
/// that must be there is, and each value set raw that an input reads the
/// engineering value of has one.
///
/// # Arguments
///
/// * `hook`   - The algorithm's hook, which names its inputs.
/// * `inputs` - This use's inputs.
/// * `vals`   - The values of the packet, which they read.
/// * `f`      - What is called with them.
///
/// # Returns
///
/// What it gives.
///
/// # Errors
///
/// Missing, if a value it reads that has no IncludeCondition isn't
/// there; BadSize, if an element it reads isn't; what [`eng_of_raw`]
/// gives, if an input reads the engineering value of a value set raw
/// that no engineering value of its type gives, which `vals` is told of
/// (see [`Look::refuse`]).
pub(crate) fn with_inputs<T>(
    hook: &Shared<Hook>,
    inputs: &[Input],
    vals: &dyn Look,
    f: impl FnOnce(&Inputs<'_>) -> T,
) -> pk::Result<T> {
    for (n, i) in inputs.iter().enumerate() {
        let Input::Value(l, path, vt, raw) = i else {
            continue;
        };
        let l = l.get(vals.recs());
        let kept = *raw == Some(RawInput::Kept);
        let v = if kept { vals.raw(l.id) } else { vals.val(l.id) };
        match v {
            Some(v) => {
                let (x, t) = compared(v, l.vt(), vt, kept, path)?;
                if kept {
                    continue;
                }
                // The input reads the engineering value, which a raw
                // value set must give: it is refused, not left out.
                if let Err(why) = eng_of_raw(t, x, vals) {
                    use crate::dynxtce::api::{
                        scalar_offset, shown, slot_offset,
                    };
                    vals.refuse(RawFault {
                        field: l.id,
                        at: scalar_offset(l.vt(), path, true).unwrap_or(0),
                        slot: slot_offset(l.vt(), path),
                        hook: hook.index(),
                        input: n,
                        got: shown(Some(x)),
                        why: why.clone(),
                    });
                    return Err(why);
                }
            }
            // Absent: as one with an IncludeCondition may be, or as one
            // withheld by its ValidityCondition is, under
            // withheld-input:absent, which makes the input optional.
            None if l.optional || optional(hook, n, vals) => {}
            None => return Err(PacketError::Missing { field: F }),
        }
    }
    let hook = hook.get(vals.recs());
    Ok(f(&Inputs::new(&hook.inputs, inputs, vals)))
}

/// Says whether a custom algorithm's input may be absent, as its hook
/// says.
///
/// # Arguments
///
/// * `hook` - The algorithm's hook.
/// * `n`    - The input's place among its inputs.
/// * `vals` - The values of the packet, for the model's records.
///
/// # Returns
///
/// Whether it may.
fn optional(hook: &Shared<Hook>, n: usize, vals: &dyn Look) -> bool {
    hook.get(vals.recs())
        .inputs
        .get(n)
        .is_some_and(|i| i.optional)
}

/// Finds the first construct of a type that the interpreter can't run.
///
/// # Arguments
///
/// * `vt`   - The type.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// What it is, or `None` if it can be run.
fn type_unsupported(vt: &VType, recs: &Records) -> Option<String> {
    let what = |s: &str| Some(format!("{s} in type {}", vt.key));
    match &vt.calibrator {
        Some(Calibrator::Context(c)) if !c.bound => {
            return what("a context calibrator not bound to the packet")
        }
        _ => {}
    }
    match &vt.enc {
        Encoding::Int(_) => {}
        Encoding::Float(_) => {}
        Encoding::String(_) => {}
        Encoding::Binary(_) => {}
        Encoding::Array(e) => return type_unsupported(&e.elem, recs),
        Encoding::Aggregate(e) => {
            for r in &e.checks {
                if let Some(w) =
                    r.criteria.iter().find_map(|t| term_unsupported(t, recs))
                {
                    return Some(w);
                }
            }
            for m in &e.members {
                if let Some(w) = type_unsupported(&m.vtype, recs) {
                    return Some(w);
                }
            }
        }
        Encoding::Xform(_) => {}
    }
    None
}

/// Finds the first construct of a term that the interpreter can't run.
///
/// # Arguments
///
/// * `t`    - The term.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// What it is, or `None` if it can be run.
fn term_unsupported(t: &Term, recs: &Records) -> Option<String> {
    match t {
        Term::Custom(_) => None,
        Term::AllOf(a) => a
            .get(recs)
            .terms
            .iter()
            .find_map(|t| term_unsupported(t, recs)),
        Term::AnyOf(a) => a
            .get(recs)
            .terms
            .iter()
            .find_map(|t| term_unsupported(t, recs)),
        Term::Criterion(c) => {
            let c = c.get(recs);
            let _ = c;
            None
        }
    }
}

/// Finds the first construct of some items that the interpreter can't run.
///
/// # Arguments
///
/// * `items` - The items.
/// * `recs`  - The records of the model.
///
/// # Returns
///
/// What it is, or `None` if they can be run.
fn items_unsupported(items: &[Item], recs: &Records) -> Option<String> {
    for it in items {
        let bad = match it {
            Item::Seek(s) => {
                let _ = s;
                None
            }
            Item::Mark(_) | Item::Pad(_) | Item::Fixed(_) => None,
            Item::Require(r) => {
                r.criteria.iter().find_map(|t| term_unsupported(t, recs))
            }
            Item::Cond(c) => c
                .criteria
                .iter()
                .find_map(|t| term_unsupported(t, recs))
                .or_else(|| items_unsupported(&c.items, recs)),
            Item::Fill(_) => None,
            Item::Value(v) => {
                let l = v.local.get(recs);
                type_unsupported(l.vt(), recs)
            }
            Item::TailSeek(_) | Item::TailPad(_) => None,
            Item::Transform(t) => items_unsupported(&t.get(recs).items, recs),
            Item::Verify(_) => None,
            Item::Segment(_) => None,
            Item::EndSeek(_) | Item::NextSeek(_) => {
                Some("a location from another entry".into())
            }
        };
        if bad.is_some() {
            return bad;
        }
    }
    None
}

/// Finds the first construct of a packet that the interpreter can't run:
/// in its own items and criteria and its bases'.
///
/// # Arguments
///
/// * `n`    - The packet.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// What it is, or `None` if the packet can be decoded and encoded.
pub fn unsupported(n: &Shared<Node>, recs: &Records) -> Option<String> {
    let found = n.chain(recs).iter().find_map(|m| {
        let m = m.get(recs);
        m.criteria
            .iter()
            .find_map(|t| term_unsupported(t, recs))
            .or_else(|| items_unsupported(&m.items, recs))
    });
    found.map(|w| format!("{}: {w}", n.get(recs).key))
}

// --- encodings ---------------------------------------------------------

/// Gives the runtime's integer encoding of an integer type.
///
/// # Arguments
///
/// * `vt` - The type, whose encoding is an IntEnc.
///
/// # Returns
///
/// The encoding; BCD's raw value is unsigned.
fn int_enc(vt: &VType) -> IntEncoding {
    let Encoding::Int(e) = &vt.enc else {
        unreachable!("an integer")
    };
    IntEncoding::from_name(&e.encoding).unwrap_or(IntEncoding::Unsigned)
}

/// Says whether an integer encoding is BCD, and if so packed.
///
/// # Arguments
///
/// * `enc` - The encoding's name.
///
/// # Returns
///
/// `None` if it isn't BCD; whether it is packed if it is.
fn bcd(enc: &str) -> Option<bool> {
    match enc {
        "BCD" => Some(false),
        "packedBCD" => Some(true),
        _ => None,
    }
}

/// Gives the runtime's byte order of an encoding, a list's bytes put in
/// a buffer the caller keeps, so that nothing is allocated or kept.
///
/// # Arguments
///
/// * `o`   - The order.
/// * `buf` - Where a list's bytes go: one for each byte of the field.
///
/// # Returns
///
/// The order.
fn byte_order<'b>(o: &Order, buf: &'b mut [u8]) -> ByteOrder<'b> {
    match o {
        Order::Be => ByteOrder::Big,
        // raw_read and raw_write read and write the layouts of Yamcs and
        // space_packet_parser themselves, and wide::read_raw and
        // wide::write_raw space_packet_parser's.
        Order::Le | Order::LeYamcs | Order::LeSpp => ByteOrder::Little,
        Order::List(l) => {
            for (d, x) in buf.iter_mut().zip(l) {
                *d = *x as u8;
            }
            ByteOrder::List(&buf[..l.len().min(buf.len())])
        }
    }
}

/// Describes an integer encoding of more than 64 bits as the wide reader
/// and writer (`crate::dynxtce::wide`) take it: its size, bit order, byte
/// order, kind of integer and BCD packing, the byte order's list put in
/// a buffer the caller keeps, so that nothing is allocated.
///
/// # Arguments
///
/// * `vt`     - The type, whose encoding is `e`.
/// * `e`      - The encoding.
/// * `buf`    - Where a byte order list's bytes go.
/// * `signed` - Whether the value read or written is signed: the
///              engineering value's sign ([`VType::signed`]) where an
///              engineering value is read or written, and the encoding's
///              where a raw value is.
///
/// # Returns
///
/// The description.
fn wide_form<'b>(
    vt: &VType,
    e: &crate::model::IntEnc,
    buf: &'b mut [u8; crate::dynxtce::wide::MAX_BYTES],
    signed: bool,
) -> crate::dynxtce::wide::Wide<'b> {
    crate::dynxtce::wide::Wide {
        bits: e.bits as u32,
        lsb: e.lsb,
        order: byte_order(&e.order, buf),
        spp: e.order == Order::LeSpp,
        enc: int_enc(vt),
        bcd: bcd(&e.encoding),
        signed,
    }
}

/// Writes a boolean's value, 0 or 1, or a boolean's raw value kept under
/// `--resolve-open unlisted-enum:accept` (undefined 13), in an integer
/// encoding of more than 64 bits: as a plain unsigned integer, whatever
/// the encoding's kind of integer or BCD.
///
/// # Arguments
///
/// * `w`    - The writer.
/// * `form` - The encoding, as [`wide_form`] describes it.
/// * `x`    - The value.
///
/// # Errors
///
/// As writing it fails.
fn write_wide_plain(
    w: &mut BitWriter<'_>,
    form: crate::dynxtce::wide::Wide<'_>,
    x: i128,
) -> pk::Result<()> {
    let form = crate::dynxtce::wide::Wide {
        signed: false,
        bcd: None,
        ..form
    };
    crate::dynxtce::wide::write(w, form, &crate::dynxtce::wide::from_i128(x))
}

/// Says whether the runtime's plain reader and writer handle an encoding:
/// most significant bit first, big endian or whole-byte little endian, at
/// most 64 bits.
///
/// # Arguments
///
/// * `bits`  - The encoding's size.
/// * `order` - Its byte order.
/// * `lsb`   - Whether its bits are least significant first.
///
/// # Returns
///
/// Whether they do.
fn fast(bits: i64, order: &Order, lsb: bool) -> bool {
    !lsb && bits <= 64
        && (matches!(order, Order::Be)
            || (matches!(order, Order::Le) && bits % 8 == 0))
}

/// Reads the raw value of an integer or float encoding.
///
/// # Arguments
///
/// * `r`     - The reader.
/// * `bits`  - The encoding's size.
/// * `order` - Its byte order.
/// * `lsb`   - Whether its bits are least significant first.
///
/// # Returns
///
/// The raw value.
///
/// # Errors
///
/// The runtime's, if the packet ends first.
fn raw_read(
    r: &mut BitReader<'_>,
    bits: i64,
    order: &Order,
    lsb: bool,
) -> pk::Result<u128> {
    if fast(bits, order, lsb) {
        Ok(r.be_or_le(bits as u32, matches!(order, Order::Le), F)? as u128)
    } else if matches!(order, Order::LeYamcs) {
        Ok(r.le_yamcs(bits as u32, F)? as u128)
    } else if matches!(order, Order::LeSpp) {
        r.le_spp_wide(bits as u32, F)
    } else {
        // At most 128 bits.
        let mut b = [0u8; 16];
        r.ordered(bits as u32, lsb, byte_order(order, &mut b), F)
    }
}

/// Writes the raw value of an integer or float encoding.
///
/// # Arguments
///
/// * `w`     - The writer.
/// * `bits`  - The encoding's size.
/// * `order` - Its byte order.
/// * `lsb`   - Whether its bits are least significant first.
/// * `v`     - The raw value.
///
/// # Errors
///
/// The runtime's, if the value doesn't fit: `OutOfRange` for a
/// space_packet_parser layout no bits read as.
fn raw_write(
    w: &mut BitWriter<'_>,
    bits: i64,
    order: &Order,
    lsb: bool,
    v: u128,
) -> pk::Result<()> {
    if fast(bits, order, lsb) {
        w.be_or_le(bits as u32, matches!(order, Order::Le), v as u64)?;
    } else if matches!(order, Order::LeYamcs) {
        w.le_yamcs(bits as u32, v as u64)?;
    } else if matches!(order, Order::LeSpp) {
        w.le_spp_wide(bits as u32, v, F)?;
    } else {
        let mut b = [0u8; 16];
        w.ordered(bits as u32, lsb, byte_order(order, &mut b), v)?;
    }
    Ok(())
}

/// The most polynomial terms or spline points the interpreter converts
/// on the stack; a calibrator with more is converted on the heap.
const ON_STACK: usize = 32;

/// Calibrates a raw value with a polynomial, as the runtime does.
///
/// # Arguments
///
/// * `c`  - The polynomial.
/// * `x`  - The raw value.
/// * `cr` - Whether its powers are correctly rounded (see
///          [`Rules::correctly_rounded`]).
///
/// # Returns
///
/// The engineering value.
fn polynomial(c: &crate::model::Polynomial, x: f64, cr: bool) -> f64 {
    if c.terms.len() <= ON_STACK {
        let mut t = [(0.0, 0i32); ON_STACK];
        for (d, (a, e)) in t.iter_mut().zip(&c.terms) {
            *d = (*a, *e as i32);
        }
        return terms(x, &t[..c.terms.len()], cr);
    }
    let t: Vec<(f64, i32)> =
        c.terms.iter().map(|(a, e)| (*a, *e as i32)).collect();
    terms(x, &t, cr)
}

/// Evaluates a polynomial's terms with the library the rules choose.
///
/// # Arguments
///
/// * `x`     - The raw value.
/// * `terms` - The (coefficient, exponent) terms.
/// * `cr`    - Whether its powers are correctly rounded.
///
/// # Returns
///
/// The engineering value.
fn terms(x: f64, terms: &[(f64, i32)], cr: bool) -> f64 {
    #[cfg(feature = "coremath-c")]
    if cr {
        return pk::correctly_rounded_polynomial(x, terms);
    }
    // Without the feature, a mission that asks for it is refused when it
    // is read, so cr is never true here.
    let _ = cr;
    pk::polynomial(x, terms)
}

/// Applies a MathOperation operator with the library the rules choose.
///
/// # Arguments
///
/// * `op` - The operator.
/// * `a`  - The first operand.
/// * `b`  - The second operand.
/// * `cr` - Whether an elementary function is correctly rounded.
///
/// # Returns
///
/// The result.
fn operate(op: pk::MathOperator, a: f64, b: f64, cr: bool) -> f64 {
    #[cfg(feature = "coremath-c")]
    if cr {
        return pk::correctly_rounded(op, a, b);
    }
    let _ = cr;
    pk::math(op, a, b)
}

/// Calibrates a raw value with a spline whose segments have orders of
/// their own, as the runtime does.
///
/// # Arguments
///
/// * `s` - The spline.
/// * `x` - The raw value.
///
/// # Returns
///
/// The engineering value.
///
/// # Errors
///
/// The runtime's, if the spline doesn't cover the value.
fn spline_orders(s: &crate::model::Spline, x: f64) -> pk::Result<f64> {
    if s.orders.len() <= ON_STACK {
        let mut o = [0u32; ON_STACK];
        for (d, v) in o.iter_mut().zip(&s.orders) {
            *d = *v as u32;
        }
        return pk::spline_orders(
            x,
            &s.points,
            &o[..s.orders.len()],
            s.extrapolate,
            F,
        );
    }
    let o: Vec<u32> = s.orders.iter().map(|v| *v as u32).collect();
    pk::spline_orders(x, &s.points, &o, s.extrapolate, F)
}
/// Converts a value of the packet to a float, as a calibrator or
/// algorithm takes it.
///
/// # Arguments
///
/// * `v` - The value.
///
/// # Returns
///
/// It as a float: a boolean is 1 or 0.
///
/// # Errors
///
/// OutOfRange, if it isn't a number.
pub(crate) fn math_value(v: &Val) -> pk::Result<f64> {
    Ok(match v {
        Val::Int(i) => *i as f64,
        Val::Big(i) | Val::RawBig(i) => crate::dynxtce::wide::to_f64(i),
        Val::Float(x) => *x,
        Val::Enum(i) => *i as f64,
        Val::Bool(b) => {
            if *b {
                1.0
            } else {
                0.0
            }
        }
        _ => return Err(PacketError::OutOfRange { field: F }),
    })
}

/// Gives the runtime's operator for a MathOperation's.
///
/// # Arguments
///
/// * `op` - The operator, as XTCE writes it.
///
/// # Returns
///
/// The runtime's.
fn math_operator(op: &str) -> pk::MathOperator {
    pk::MathOperator::from_name(op).unwrap_or(pk::MathOperator::Max)
}

/// Evaluates a MathOperation's expression tree.
///
/// # Arguments
///
/// * `e`    - The tree.
/// * `x`    - The value being calibrated, which `ThisParameterOperand` stands
///            for.
/// * `vals` - The values of the packet, which other operands read.
///
/// # Returns
///
/// The value.
///
/// # Errors
///
/// Missing, if a value it reads isn't there; BadSize, if an element it
/// reads isn't; Undefined, if an operation is one XTCE leaves undefined,
/// unless [`Rules::float_result`] (undefined 47).
pub(crate) fn math(e: &Expr, x: f64, vals: &dyn Look) -> pk::Result<f64> {
    Ok(match e {
        Expr::Const(c) => *c,
        Expr::Raw => x,
        Expr::Value(r) => {
            let r = r.get(vals.recs());
            let l =
                r.local.as_ref().expect("a bound ValueRef").get(vals.recs());
            if r.raw {
                // The raw value kept beside the value, as a comparison of
                // it reads it.
                let t = r.vtype.as_deref().expect("a raw value's type");
                let v =
                    vals.raw(l.id).ok_or(PacketError::Missing { field: F })?;
                let (v, _) = compared(v, l.vt(), t, true, &r.member)?;
                math_value(v)?
            } else {
                let v =
                    vals.val(l.id).ok_or(PacketError::Missing { field: F })?;
                let (v, vt) = reach(v, l.vt(), &r.member)?;
                math_value(&*eng_view(v, vt, vals)?)?
            }
        }
        Expr::Op(op, args) => {
            let a = math(&args[0], x, vals)?;
            let b = match args.get(1) {
                Some(b) => math(b, x, vals)?,
                None => 0.0,
            };
            let o = math_operator(op);
            let r = operate(o, a, b, vals.rules().correctly_rounded);
            if vals.rules().float_result {
                r
            } else {
                pk::defined(o, a, b, r, F)?
            }
        }
    })
}

/// Picks the calibrator of a context calibrator: that of the first case
/// whose criteria hold, or the default.
///
/// # Arguments
///
/// * `c`    - The context calibrator, bound to the packet.
/// * `vals` - The values of the packet, which the criteria read.
///
/// # Returns
///
/// The calibrator, or `None` for none.
///
/// # Errors
///
/// BadSize, if a criterion reads an element that isn't there;
/// Calibration, if no case holds and there is no default, under
/// `--resolve-open context-no-match:runtime-error` (undefined 94).
fn choose<'c>(
    c: &'c crate::model::ContextCal,
    vals: &dyn Look,
) -> pk::Result<Option<&'c Calibrator>> {
    // Under validity-effect:withhold-calibration the cases see a value
    // withheld by its ValidityCondition as absent (undefined 119).
    let held = crate::dynxtce::alarms::Held::new(vals, &c.held, None);
    let seen: &dyn Look = if c.held.is_empty() { vals } else { &held };
    for case in &c.cases {
        let CalCase::Bound(terms, cal) = case else {
            unreachable!("a bound context calibrator")
        };
        let mut ok = true;
        for t in terms {
            if !term(t, seen)? {
                ok = false;
                break;
            }
        }
        if ok {
            return Ok(Some(cal));
        }
    }
    if c.refuse_unmatched {
        return Err(PacketError::Calibration { field: F });
    }
    Ok(c.default.as_deref())
}

/// Calibrates a raw value.
///
/// # Arguments
///
/// * `cal`  - The calibrator, or `None` for none.
/// * `x`    - The raw value.
/// * `vals` - The values of the packet, which a math or context calibrator
///            reads.
///
/// # Returns
///
/// The engineering value.
///
/// # Errors
///
/// The runtime's, if a spline doesn't cover the value; Missing, if a value
/// a calibrator reads isn't there.
pub(crate) fn apply(
    cal: Option<&Calibrator>,
    x: f64,
    vals: &dyn Look,
) -> pk::Result<f64> {
    Ok(match cal {
        None => x,
        Some(Calibrator::Poly(p)) => {
            polynomial(p, x, vals.rules().correctly_rounded)
        }
        Some(Calibrator::Spline(s)) => {
            // Under spline-extrapolate:clamp (incomplete 8) or
            // spline-outside:clamp (undefined 96), a value outside the
            // points takes the nearer end point's value.
            let x = s.clamp_range().map_or(x, |(lo, hi)| x.clamp(lo, hi));
            let order = s.order as u32;
            if s.earlier_at_shared {
                // spline-point-order:step-above (undefined 118).
                pk::spline_step_above(x, &s.points, order, s.extrapolate, F)?
            } else if s.orders.is_empty() {
                pk::spline(x, &s.points, order, s.extrapolate, F)?
            } else {
                spline_orders(s, x)?
            }
        }
        Some(Calibrator::Math(m)) => math(&m.expr, x, vals)?,
        Some(Calibrator::Context(c)) => apply(choose(c, vals)?, x, vals)?,
        // Its curve gives the raw value, so the engineering value is the
        // curve's inverse.
        Some(Calibrator::Direct(d)) => invert(Some(&d.curve), x, vals, false)?,
    })
}

/// Inverts a calibrator.
///
/// # Arguments
///
/// * `cal`    - The calibrator, or `None` for none.
/// * `y`      - The engineering value.
/// * `vals`   - The values of the packet, which a context calibrator's
///              criteria read.
/// * `refuse` - Whether a calibrator the document gives is refused
///              rather than inverted, as `--resolve-open
///              calibrator-inverse:reject` asks of a telemetry type's
///              (undefined 158); a context calibrator's criteria are
///              still evaluated, and refuse only where they pick one.
///
/// # Returns
///
/// The raw value.
///
/// # Errors
///
/// NotInvertible, if the calibrator can't be inverted, or `refuse` holds
/// and one would be; the runtime's, if a spline doesn't cover the value.
fn invert(
    cal: Option<&Calibrator>,
    y: f64,
    vals: &dyn Look,
    refuse: bool,
) -> pk::Result<f64> {
    match cal {
        None => Ok(y),
        Some(Calibrator::Context(c)) => {
            let picked = choose(c, vals)?;
            invert(picked, y, vals, refuse && c.given(picked))
        }
        Some(_) if refuse => Err(PacketError::NotInvertible { field: F }),
        Some(Calibrator::Poly(p)) => {
            if !p.invertible() {
                return Err(PacketError::NotInvertible { field: F });
            }
            Ok(pk::polynomial_inverse(y, p.intercept(), p.slope()))
        }
        Some(Calibrator::Spline(s)) => {
            if !s.invertible() {
                return Err(PacketError::NotInvertible { field: F });
            }
            pk::spline_inverse(y, &s.points, s.extrapolate, F)
        }
        Some(Calibrator::Math(_)) => {
            Err(PacketError::NotInvertible { field: F })
        }
        // Its curve gives the raw value of the engineering value.
        Some(Calibrator::Direct(d)) => apply(Some(&d.curve), y, vals),
    }
}

/// Calibrates a raw value of a type.
///
/// # Arguments
///
/// * `vt`   - The type.
/// * `x`    - The raw value.
/// * `vals` - The values of the packet.
///
/// # Returns
///
/// The engineering value.
///
/// # Errors
///
/// As [`apply`]'s; OutOfRange, under `--resolve-open
/// valid-range-domain:raw`, if the raw value lies outside the type's
/// ValidRange, unless `valid-range:accept` takes it.
fn calibrate(vt: &VType, x: f64, vals: &dyn Look) -> pk::Result<f64> {
    if !vals.rules().accept_out_of_range {
        check_raw(vt, x)?;
    }
    apply(vt.calibrator.as_ref(), x, vals)
}

/// Checks a calibrated type's raw value against its ValidRange, where
/// `--resolve-open valid-range-domain:raw` applies it to the raw value.
///
/// # Arguments
///
/// * `vt` - The type.
/// * `x`  - The raw value.
///
/// # Errors
///
/// OutOfRange, if the type has such ranges and the value lies in none.
fn check_raw(vt: &VType, x: f64) -> pk::Result<()> {
    if vt.valid_raw.is_empty() || vt.valid_raw.iter().any(|b| in_band(b, x)) {
        Ok(())
    } else {
        Err(PacketError::OutOfRange { field: F })
    }
}

/// Says whether a double lies in a band.
///
/// # Arguments
///
/// * `b` - The band.
/// * `x` - The value.
///
/// # Returns
///
/// Whether it does.
fn in_band(b: &crate::model::Band, x: f64) -> bool {
    pk::in_band(
        x,
        b.lo.as_ref().map(|n| n.as_f64()),
        b.lo_incl,
        b.hi.as_ref().map(|n| n.as_f64()),
        b.hi_incl,
    )
}

/// Inverts a type's calibrator.
///
/// # Arguments
///
/// * `vt`   - The type.
/// * `y`    - The engineering value.
/// * `vals` - The values of the packet.
///
/// # Returns
///
/// The raw value.
///
/// # Errors
///
/// As [`invert`]'s, NotInvertible too where the type's `refuse_inverse`
/// refuses to invert its calibrator; OutOfRange, under `--resolve-open
/// valid-range-domain:raw`, if the raw value, rounded as an integer
/// encoding rounds it, lies outside the type's ValidRange.
fn uncalibrate(vt: &VType, y: f64, vals: &dyn Look) -> pk::Result<f64> {
    let x = invert(vt.calibrator.as_ref(), y, vals, vt.refuse_inverse)?;
    if !vt.valid_raw.is_empty() {
        let raw = match &vt.enc {
            Encoding::Int(_) => pk::rounded(x, round_mode(vt, vals)),
            _ => x,
        };
        check_raw(vt, raw)?;
    }
    Ok(x)
}

/// Gives a string type's StringSpec.
///
/// # Arguments
///
/// * `e` - The string encoding.
///
/// # Returns
///
/// The spec.
fn spec(e: &crate::model::StringEnc) -> StringSpec<'_> {
    let charset = Charset::from_name(&e.charset).unwrap_or(Charset::Utf8);
    StringSpec {
        fixed_bits: e.fixed_bits.map(|b| b as usize),
        max_bits: e.max_bits as usize,
        terminator: e.terminator.as_deref(),
        size_tag_bits: e.size_tag_bits.unwrap_or(0) as u32,
        tag_little: e.tag_little,
        charset,
        tag_unit: e.tag_unit,
        must_fill: e.must_fill,
        always_terminated: e.always_terminated,
        sized: false,
    }
}

/// Gives the runtime's float format.
///
/// # Arguments
///
/// * `fmt` - The XTCE format's name.
///
/// # Returns
///
/// The format.
fn float_format(fmt: &str) -> FloatFormat {
    FloatFormat::from_name(fmt).unwrap_or(FloatFormat::Ieee)
}

/// Says whether a type is a string or binary value whose bytes are least
/// significant bit first.
///
/// # Arguments
///
/// * `vt` - The type.
///
/// # Returns
///
/// Whether it is.
fn lsb_bytes(vt: &VType) -> bool {
    match &vt.enc {
        Encoding::String(e) => e.lsb,
        Encoding::Binary(e) => e.lsb,
        _ => false,
    }
}

// --- sizes -------------------------------------------------------------

/// Gives the value that a bound DynSize adjusts: the value it reads, or
/// for a DiscreteLookupList the value of the first entry whose criteria
/// hold, or its default.
///
/// # Arguments
///
/// * `d`     - The DynSize.
/// * `vals`  - The values of the packet so far.
/// * `inner` - The members of the aggregate the value is in, which a member's
///             size may come from.
///
/// # Returns
///
/// The value, as a float.
///
/// # Errors
///
/// BadSize, if the value isn't there, or an element it reads isn't.
fn source(d: &DynSize, vals: &dyn Look, inner: Inner<'_>) -> pk::Result<f64> {
    if let Some(m) = &d.member {
        // A member's size from an earlier member of its aggregate, or of
        // one enclosing it (member-reference:yamcs).
        let bad = || PacketError::BadSize { field: F };
        let mut at = inner;
        for _ in 0..d.up {
            at = *at.outer.ok_or_else(bad)?;
        }
        let i = at.members.iter().position(|x| &x.ident == m);
        return match i.map(|i| (&at.members[i], at.vals.get(i))) {
            Some((m, Some(Val::Maybe(x, true)))) => {
                as_size(&*eng_view(x, &m.vtype, vals)?)
            }
            // Left out, so filled in from its array's length.
            Some((m, Some(Val::Maybe(_, false)))) => match &m.fill {
                Some(fl) => Ok(filled(fl, at)? as f64),
                None => Err(PacketError::Missing { field: F }),
            },
            Some((m, Some(x))) => as_size(&*eng_view(x, &m.vtype, vals)?),
            _ => Err(bad()),
        };
    }
    if let Some(lookup) = &d.lookup {
        for (crit, v) in lookup {
            let mut ok = true;
            for t in crit {
                if !term(t, vals)? {
                    ok = false;
                    break;
                }
            }
            if ok {
                return Ok(*v as f64);
            }
        }
        return Ok(d.default as f64);
    }
    let l = d.local.as_ref().expect("a bound DynSize");
    // A value with an IncludeCondition is absent when it doesn't hold
    // (size-absent:runtime-error).
    let absent = if l.get(vals.recs()).optional {
        PacketError::Missing { field: F }
    } else {
        PacketError::BadSize { field: F }
    };
    let v = vals.val(l.get(vals.recs()).id).ok_or(absent)?;
    let (x, xvt) = reach(v, l.get(vals.recs()).vt(), &d.path)?;
    as_size(&*eng_view(x, xvt, vals)?)
}

/// Gives the value encoding fills a member in with that the application
/// left out, from the length of the array it counts, as Yamcs does
/// (`--match-implementation member-reference:yamcs`).
///
/// # Arguments
///
/// * `fl` - How the member is filled in.
/// * `at` - The aggregate the member and the array are members of.
///
/// # Returns
///
/// The value.
///
/// # Errors
///
/// BadSize, if the array isn't there or no value gives its length.
fn filled(fl: &crate::model::MemberFill, at: Inner<'_>) -> pk::Result<i64> {
    let i = at.members.iter().position(|x| x.ident == fl.array);
    let len = match i.and_then(|i| at.vals.get(i)) {
        Some(Val::Arr(_, used)) => *used,
        _ => return Err(PacketError::BadSize { field: F }),
    };
    let d = &fl.size;
    if d.positive {
        pk::positive(len, F)?;
    }
    pk::size_source(
        len,
        d.slope,
        d.intercept,
        d.unit as u32,
        d.factor as usize,
        F,
    )
}

/// Gives the number a value that gives a size or count stands for.
///
/// # Arguments
///
/// * `x` - The value: an integer, or under `--resolve-open
///         size-value:whole-number` a float or an enumeration.
///
/// # Returns
///
/// The number, as a float.
///
/// # Errors
///
/// BadSize, if the value isn't a number.
fn as_size(x: &Val) -> pk::Result<f64> {
    Ok(match x {
        Val::Int(i) => *i as f64,
        Val::Big(i) | Val::RawBig(i) => crate::dynxtce::wide::to_f64(i),
        Val::Enum(i) => *i as f64,
        Val::Float(f) => *f,
        Val::Bool(b) => *b as u8 as f64,
        _ => return Err(PacketError::BadSize { field: F }),
    })
}

/// Gives the size or count a DynSize gives.
///
/// # Arguments
///
/// * `d`     - The DynSize.
/// * `vals`  - The values of the packet so far.
/// * `inner` - The members of the aggregate the value is in, which a member's
///             size may come from.
///
/// # Returns
///
/// The size, less the StartingIndex it subtracts, times the sizes of the
/// other dimensions and its factor.
///
/// # Errors
///
/// BadSize, if a size isn't one its DynSize allows.
fn size_of(
    d: &DynSize,
    vals: &dyn Look,
    inner: Inner<'_>,
) -> pk::Result<usize> {
    size_in(d, d.unit, d.max, vals, inner)
}

/// Gives the size in bits of binary data that is read and written by its
/// bits, as [`DynSize::in_bits`] does, without copying the DynSize.
///
/// # Arguments
///
/// * `d`     - The DynSize, in whole bytes.
/// * `vals`  - The values of the packet so far.
/// * `inner` - The members of the aggregate the value is in, which a member's
///             size may come from.
///
/// # Returns
///
/// The size in bits.
///
/// # Errors
///
/// As [`size_of`]'s.
fn bits_of(
    d: &DynSize,
    vals: &dyn Look,
    inner: Inner<'_>,
) -> pk::Result<usize> {
    size_in(d, 1, d.max.saturating_mul(8), vals, inner)
}

/// Gives the size or count a DynSize gives, in units and up to a most
/// that may be other than its own.
///
/// # Arguments
///
/// * `d`     - The DynSize.
/// * `unit`  - 8 for a size in bits used in whole bytes, otherwise 1.
/// * `max`   - The most it may give, in those units.
/// * `vals`  - The values of the packet so far.
/// * `inner` - The members of the aggregate the value is in, which a member's
///             size may come from.
///
/// # Returns
///
/// As [`size_of`].
///
/// # Errors
///
/// As [`size_of`]'s.
fn size_in(
    d: &DynSize,
    unit: i64,
    max: i64,
    vals: &dyn Look,
    inner: Inner<'_>,
) -> pk::Result<usize> {
    let x = source(d, vals, inner)?;
    let (x, slope, intercept) = match &d.minus {
        // The EndingIndex's adjusted value less the StartingIndex's.
        Some(m) => {
            let y = source(m, vals, inner)?;
            (
                d.slope * x + d.intercept - (m.slope * y + m.intercept),
                1.0,
                0.0,
            )
        }
        None => (x, d.slope, d.intercept),
    };
    let n =
        pk::dynamic_size(x, slope, intercept, unit as u32, max as usize, F)?;
    let mut n = if d.positive { pk::positive(n, F)? } else { n };
    // The sizes of the other dimensions that other values give.
    for t in &d.times {
        n *= size_of(t, vals, inner)?;
    }
    Ok(n * d.factor as usize)
}

/// Gives a count, fixed or from another value.
///
/// # Arguments
///
/// * `c`     - The count.
/// * `vals`  - The values of the packet so far.
/// * `inner` - The members of the aggregate the value is in, which a member's
///             size may come from.
///
/// # Returns
///
/// The count.
///
/// # Errors
///
/// As [`size_of`]'s.
fn count_of(c: &Count, vals: &dyn Look, inner: Inner<'_>) -> pk::Result<i64> {
    match c {
        Count::Int(n) => Ok(*n),
        Count::Dyn(d) => Ok(size_of(d, vals, inner)? as i64),
    }
}

/// Gives how many times a fixed value is there, and the bits between.
///
/// # Arguments
///
/// * `f`    - The fixed value.
/// * `vals` - The values of the packet so far.
///
/// # Returns
///
/// (times, bits between).
///
/// # Errors
///
/// As [`size_of`]'s; BadSize, if it is there fewer than once, as XTCE
/// says a RepeatEntry Count "must be positive".
fn fixed_run(f: &Fixed, vals: &dyn Look) -> pk::Result<(usize, usize)> {
    let n = count_of(&f.count, vals, OUTER)?;
    let gap = count_of(&f.gap, vals, OUTER)?;
    if n < 1 || gap < 0 {
        return Err(PacketError::BadSize { field: F });
    }
    Ok((n as usize, gap as usize))
}

/// Gives a count, fixed or from a value of the packet outside any
/// aggregate, as encoding works it out.
///
/// # Arguments
///
/// * `c`    - The count.
/// * `vals` - The values of the packet so far.
///
/// # Returns
///
/// The count, or `None` if the value isn't there or gives no count the
/// DynSize allows, which encoding then reports.
pub(crate) fn outer_count(c: &Count, vals: &dyn Look) -> Option<usize> {
    count_of(c, vals, OUTER).ok().map(|n| n as usize)
}

/// Gives the bits a Span covers.
///
/// # Arguments
///
/// * `sp`   - The span.
/// * `vals` - The values of the packet so far.
///
/// # Returns
///
/// The bits.
///
/// # Errors
///
/// As [`size_of`]'s.
fn span(sp: &crate::model::Span, vals: &dyn Look) -> pk::Result<usize> {
    let count = count_of(&sp.count, vals, OUTER)? as usize;
    let gap = count_of(&sp.gap, vals, OUTER)? as usize;
    let bits = pk::span_bits(count, sp.each as usize, gap);
    // Binary data that occupies the rest of its last byte too
    // (binary-span:whole-bytes, incomplete 6).
    Ok(if sp.whole {
        bits.next_multiple_of(8)
    } else {
        bits
    })
}

/// Gives the offset of a Seek: its bits, less those it backs up and
/// those of the entry it places from the end.
///
/// # Arguments
///
/// * `s`    - The Seek.
/// * `vals` - The values of the packet so far.
///
/// # Returns
///
/// The offset in bits.
///
/// # Errors
///
/// As [`size_of`]'s.
fn seek_offset(s: &crate::model::Seek, vals: &dyn Look) -> pk::Result<i64> {
    let mut off = count_of(&s.offset, vals, OUTER)? - s.back;
    for sp in &s.spans {
        off -= span(sp, vals)? as i64;
    }
    for d in &s.dists {
        off -= size_of(d, vals, OUTER)? as i64;
    }
    Ok(off)
}

/// Gives the bits a TailSeek goes back from the end.
///
/// # Arguments
///
/// * `t`    - The TailSeek.
/// * `vals` - The values of the packet so far.
///
/// # Returns
///
/// The bits.
///
/// # Errors
///
/// As [`size_of`]'s.
fn tail_back(t: &crate::model::TailSeek, vals: &dyn Look) -> pk::Result<usize> {
    let mut back = t.back as usize;
    for sp in &t.spans {
        back += span(sp, vals)?;
    }
    for d in &t.dists {
        back += size_of(d, vals, OUTER)?;
    }
    Ok(back)
}

/// Rounds a calibrated integer's engineering value to the integer its
/// type holds by its own `sizeInBits` and `signed`.
///
/// # Arguments
///
/// * `vt`   - The type.
/// * `y`    - The engineering value.
/// * `vals` - The values of the packet, which say how it is rounded.
///
/// # Returns
///
/// The integer.
///
/// # Errors
///
/// OutOfRange, if the type can't hold it.
fn round_int(vt: &VType, y: f64, vals: &dyn Look) -> pk::Result<i128> {
    let (lo, lim) = rounding_bounds(vt);
    let v = pk::round_to_int(y, lo, lim, F, round_mode(vt, vals))?;
    Ok(if vt.signed() {
        v as i64 as i128
    } else {
        v as u64 as i128
    })
}

/// Gives the bounds a calibrated integer's engineering value is rounded
/// into: those its type holds by its own `sizeInBits` and `signed`, not
/// its generated field's wider ones.
///
/// # Arguments
///
/// * `vt` - The type.
///
/// # Returns
///
/// The smallest value, and one more than the largest, as doubles.
fn rounding_bounds(vt: &VType) -> (f64, f64) {
    let (lo, hi) = crate::dynxtce::RangeOf::own_limits(vt)
        .unwrap_or_else(|| crate::dynxtce::RangeOf::field_limits(vt));
    // Every limit is 0 or a power of two, give or take one, which a
    // double holds as the power of two: the bound above the largest.
    (lo as f64, hi as f64 + 1.0)
}

/// Rounds a calibrated integer's engineering value to the integer its
/// type holds, and puts it in a value's storage: one of more than 64 bits
/// (`--resolve-open wide-calibration:double`) as a wide integer.
///
/// # Arguments
///
/// * `vt`   - The type.
/// * `y`    - The engineering value.
/// * `dst`  - Where the value goes.
/// * `vals` - The values of the packet, which say how it is rounded.
///
/// # Errors
///
/// OutOfRange, if the type can't hold it.
fn put_rounded(
    vt: &VType,
    y: f64,
    dst: &mut Val,
    vals: &dyn Look,
) -> pk::Result<()> {
    if !vt.wide() {
        *dst = Val::Int(round_int(vt, y, vals)?);
        return Ok(());
    }
    let (lo, lim) = rounding_bounds(vt);
    // Every whole double in the range converts exactly.
    let v = pk::round_to_int(y, lo, lim, F, round_mode(vt, vals))?;
    let x = if vt.signed() {
        crate::dynxtce::wide::from_i128(v as i128)
    } else {
        crate::dynxtce::wide::from_u128(v as u128)
    };
    put_big(dst, x);
    Ok(())
}

/// Says how a value of a type is rounded to an integer in the packet
/// being decoded or encoded, as `--resolve-open calibrated-rounding`
/// says (see [`crate::resolve::rounding`]).
///
/// # Arguments
///
/// * `vt`   - The value's type.
/// * `vals` - The values of the packet, which say which rounding its plan
///            asks for.
///
/// # Returns
///
/// The rounding.
fn round_mode(vt: &VType, vals: &dyn Look) -> pk::Rounding {
    crate::resolve::rounding(vals.rules().round_all, vt.calibrator.is_some())
}

// --- decoding ----------------------------------------------------------

/// The choices `--resolve-open` makes that decoding and encoding apply
/// value by value. The default is each issue's default.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Rules {
    /// The rounding every value made an integer takes, as
    /// `calibrated-rounding:half-away`, `half-even` and `toward-zero` ask;
    /// `None` to round as Yamcs does, half up through a calibrator and
    /// towards zero without one (see [`crate::resolve::rounding`]).
    pub round_all: Option<pk::Rounding>,
    /// Whether decoding takes a value outside its type's valid ranges,
    /// as `valid-range:accept` asks; encoding refuses one all the same.
    pub accept_out_of_range: bool,
    /// Whether decoding and encoding take an enumerated value that no
    /// label lists, as `unlisted-enum:accept` asks.
    pub accept_unlisted: bool,
    /// Whether the elementary functions are computed correctly rounded,
    /// by CORE-MATH, as `calibration-precision:correctly-rounded` asks,
    /// rather than by libm; only with the coremath-c feature.
    pub correctly_rounded: bool,
    /// Whether a comparison of a value with another or with a constant is
    /// false when a value is absent, as `absent-compare:false` asks,
    /// rather than an absent value being below any value and equal to
    /// another absent one.
    pub absent_false: bool,
    /// Whether an alarm's level is the most severe of all its contexts
    /// whose criteria hold, as `context-alarms:most-severe` asks, rather
    /// than the first's.
    pub most_severe_contexts: bool,
    /// Whether an alarm whose context raises nothing goes on to the next
    /// context whose criteria hold, and then to its default, as
    /// `context-alarms:fall-through` asks.
    pub fall_through_contexts: bool,
    /// Whether, under `fall_through_contexts`, a context whose criteria
    /// hold and that holds the alarm raised, waiting for its own
    /// minConformance samples in limits, judges the sample itself, as
    /// `context-held-alarm:alarm-state` asks (incomplete 34).
    pub held_contexts: bool,
    /// Whether an alarm with contexts and no DefaultAlarm gives a sample
    /// no level where none of its contexts' criteria hold, as
    /// `context-none-active:no-level` asks (incomplete 42), the sample
    /// recorded but not counted, rather than the level normal.
    pub unmatched_no_level: bool,
    /// Whether a finite value too large for an IEEE 754 encoding is
    /// encoded as an infinity, as `float-overflow:ieee-overflow` asks,
    /// rather than refused as out of range (undefined 98).
    pub ieee_overflow: bool,
    /// Whether an operation of a MathOperation that XTCE leaves undefined,
    /// such as `/` by 0, gives its floating-point result, as
    /// `undefined-arithmetic:float-result` asks, rather than failing with
    /// `Undefined` (undefined 47).
    pub float_result: bool,
    /// Whether encoding skips checking a raw value a program gave against
    /// its type's valid ranges, as the store's `skip_raw_range_check`
    /// asks, so that a test can send a value no
    /// engineering value gives. Not a `--resolve-open` choice: a store's
    /// setting, which packing copies here; the check against the
    /// encoding is made all the same.
    pub skip_raw_range: bool,
}

impl Rules {
    /// Gives the rules a mission's `--resolve-open` readings ask for; the
    /// store's own setting, `skip_raw_range`, is false.
    ///
    /// # Arguments
    ///
    /// * `r` - The readings.
    ///
    /// # Returns
    ///
    /// The rules.
    pub(crate) fn of(r: &crate::resolve::Resolutions) -> Self {
        Rules {
            round_all: crate::resolve::round_all(r.get("calibrated-rounding")),
            accept_out_of_range: r.is("valid-range", "accept"),
            accept_unlisted: r.is("unlisted-enum", "accept"),
            correctly_rounded: r
                .is("calibration-precision", "correctly-rounded"),
            absent_false: r.is("absent-compare", "false"),
            most_severe_contexts: r.is("context-alarms", "most-severe"),
            fall_through_contexts: r.is("context-alarms", "fall-through"),
            held_contexts: r.is("context-held-alarm", "alarm-state"),
            unmatched_no_level: r.is("context-none-active", "no-level"),
            ieee_overflow: r.is("float-overflow", "ieee-overflow"),
            float_result: r.is("undefined-arithmetic", "float-result"),
            // A store's setting, not the mission's: packing copies it.
            skip_raw_range: false,
        }
    }
}

/// Storage a decoding reuses: a string's bytes as they are on the wire,
/// and the text of a boolean encoded as a string.
#[derive(Debug, Clone, Default)]
pub struct Bufs {
    /// A string's bytes as they are on the wire.
    pub wire: Vec<u8>,
    /// The text of a boolean encoded as a string.
    pub text: String,
}

/// Reads one value into its storage, which keeps the room it has.
///
/// # Arguments
///
/// * `r`     - The reader.
/// * `vt`    - Its type.
/// * `dst`   - Its storage: a value of its type, as [`template`] makes it.
/// * `vals`  - The values of the packet so far, which sizes come from.
/// * `inner` - The members of the aggregate the value is in, which a member's
///             size may come from.
/// * `bufs`  - Storage the decoding reuses.
///
/// # Errors
///
/// The runtime's.
fn read_into(
    r: &mut BitReader<'_>,
    vt: &VType,
    dst: &mut Val,
    vals: &dyn Look,
    inner: Inner<'_>,
    bufs: &mut Bufs,
) -> pk::Result<()> {
    if lsb_bytes(vt) {
        r.set_lsb(true);
        let v = read_plain(r, vt, dst, vals, inner, bufs);
        r.set_lsb(false);
        v?;
    } else {
        read_plain(r, vt, dst, vals, inner, bufs)?;
    }
    single(vt, dst)?;
    check_chars(vt, dst)?;
    let rules = vals.rules();
    if !rules.accept_out_of_range {
        check_valid(vt, dst)?;
    }
    if !rules.accept_unlisted {
        check_listed(vt, dst)?;
    }
    Ok(())
}

/// Checks that an enumerated value is one a label of its type lists.
///
/// # Arguments
///
/// * `vt` - The type.
/// * `v`  - The value.
///
/// # Errors
///
/// InvalidValue, if no label lists it.
fn check_listed(vt: &VType, v: &Val) -> pk::Result<()> {
    if vt.kind != "enum" {
        return Ok(());
    }
    let listed = match v {
        Val::Enum(x) => {
            vt.labels.iter().any(|l| l.value <= *x && *x <= l.max_value)
        }
        Val::Big(x) => crate::dynxtce::wide::to_i64(x).is_some_and(|x| {
            vt.labels.iter().any(|l| l.value <= x && x <= l.max_value)
        }),
        _ => true,
    };
    if listed {
        Ok(())
    } else {
        Err(PacketError::InvalidValue { field: F })
    }
}

/// Reads a lone value, outside any packet, into its storage.
///
/// # Arguments
///
/// * `r`    - The reader.
/// * `vt`   - Its type.
/// * `dst`  - Its storage.
/// * `vals` - The functions the application has supplied, and no values.
/// * `bufs` - Storage the decoding reuses.
///
/// # Errors
///
/// The runtime's.
pub(crate) fn read_value(
    r: &mut BitReader<'_>,
    vt: &VType,
    dst: &mut Val,
    vals: &Values,
    bufs: &mut Bufs,
) -> pk::Result<()> {
    read_into(r, vt, dst, vals, OUTER, bufs)
}

/// Reads one value into its storage, in the reader's usual bit order.
///
/// # Arguments
///
/// * `r`     - The reader.
/// * `vt`    - Its type.
/// * `dst`   - Its storage.
/// * `vals`  - The values of the packet so far, which sizes come from.
/// * `inner` - The members of the aggregate the value is in, which a member's
///             size may come from.
/// * `bufs`  - Storage the decoding reuses.
///
/// # Errors
///
/// The runtime's.
fn read_plain(
    r: &mut BitReader<'_>,
    vt: &VType,
    dst: &mut Val,
    vals: &dyn Look,
    inner: Inner<'_>,
    bufs: &mut Bufs,
) -> pk::Result<()> {
    match &vt.enc {
        Encoding::Aggregate(e) => {
            if !matches!(dst, Val::Agg(_)) {
                *dst = template(vt);
            }
            read_members(r, e, dst, vals, inner, bufs)
        }
        Encoding::Array(e) => {
            let n = count_of(&e.count, vals, inner)? as usize;
            if !matches!(dst, Val::Arr(..)) {
                *dst = template(vt);
            }
            let Val::Arr(es, used) = dst else {
                unreachable!("an array")
            };
            // Room for the most elements its count allows was made with the
            // storage: every array decoded has a largest count.
            debug_assert!(es.len() >= n, "storage made too small");
            while es.len() < n {
                es.push(template(&e.elem));
            }
            *used = n;
            for (i, x) in es.iter_mut().take(n).enumerate() {
                if i > 0 && !matches!(e.gap, Count::Int(0)) {
                    r.skip(count_of(&e.gap, vals, inner)?, F)?;
                }
                read_into(r, &e.elem, x, vals, inner, bufs)?;
            }
            Ok(())
        }
        Encoding::Int(e) if e.bits > 64 => {
            let mut ob = [0u8; crate::dynxtce::wide::MAX_BYTES];
            let w = wide_form(vt, e, &mut ob, vt.signed());
            *dst = if vt.kind == "float" {
                let x = crate::dynxtce::wide::read_f64(r, w)?;
                Val::Float(calibrate(vt, x, vals)?)
            } else if vt.kind == "int" && vt.calibrator.is_some() {
                let y =
                    calibrate(vt, crate::dynxtce::wide::read_f64(r, w)?, vals)?;
                return put_rounded(vt, y, dst, vals);
            } else if vt.kind == "bool" {
                let w = crate::dynxtce::wide::Wide { signed: false, ..w };
                let x = crate::dynxtce::wide::read(r, w)?;
                let wide = crate::dynxtce::wide::from_i128;
                // A raw value other than 0 and 1 is refused, or kept under
                // unlisted-enum:accept (undefined 13), while an i128 holds
                // it.
                if x != wide(0) && x != wide(1) {
                    match crate::dynxtce::wide::to_i128(&x) {
                        Some(raw) if vt.bool_raw => Val::Int(raw),
                        _ => {
                            return Err(PacketError::InvalidValue { field: F })
                        }
                    }
                } else {
                    Val::Bool(x != wide(0))
                }
            } else {
                let x = crate::dynxtce::wide::read(r, w)?;
                put_big(dst, x);
                return Ok(());
            };
            Ok(())
        }
        Encoding::Int(e) => {
            let bits = e.bits as u32;
            let mut raw = raw_read(r, e.bits, &e.order, e.lsb)? as u64;
            if let Some(packed) = bcd(&e.encoding) {
                raw = pk::bcd_decode(raw, bits, packed, F)?;
            }
            let enc = int_enc(vt);
            if vt.kind == "int" && vt.calibrator.is_some() {
                let y = calibrate(vt, pk::int_to_f64(raw, bits, enc), vals)?;
                return put_rounded(vt, y, dst, vals);
            }
            *dst = match vt.kind.as_str() {
                "int" if vt.signed() => {
                    Val::Int(pk::to_signed(raw, bits, enc) as i128)
                }
                "int" => Val::Int(raw as i128),
                "enum" if vt.signed() => {
                    Val::Enum(pk::to_signed(raw, bits, enc))
                }
                "enum" => Val::Enum(raw as i64),
                // A raw value other than 0 and 1 is kept under
                // unlisted-enum:accept, and refused under runtime-error
                // (undefined 13).
                "bool" if raw > 1 && vt.bool_raw => Val::Int(raw as i128),
                "bool" if raw > 1 => {
                    return Err(PacketError::InvalidValue { field: F });
                }
                "bool" => Val::Bool(raw != 0),
                _ => Val::Float(calibrate(
                    vt,
                    pk::int_to_f64(raw, bits, enc),
                    vals,
                )?),
            };
            Ok(())
        }
        Encoding::Float(e) => {
            let raw = raw_read(r, e.bits, &e.order, e.lsb)?;
            let x = float_value(e, raw)?;
            let y = calibrate(vt, x, vals)?;
            // A calibrated integer type in a float encoding (undefined
            // 65): rounded as one in an integer encoding is.
            if vt.kind == "int" {
                return put_rounded(vt, y, dst, vals);
            }
            *dst = Val::Float(y);
            Ok(())
        }
        Encoding::Binary(e) => {
            let n = match &e.dyn_ {
                // In bits, where it need not be whole bytes.
                Some(d) if e.dyn_bits => bits_of(d, vals, inner)?,
                Some(d) => size_of(d, vals, inner)?,
                None if e.rest => r.rest_bytes((e.bits / 8) as usize, F)?,
                None => (e.bits / 8) as usize,
            };
            if vt.kind == "string" {
                r.bytes_reuse(n, &mut bufs.wire, F)?;
                let text = std::str::from_utf8(&bufs.wire)
                    .map_err(|_| PacketError::InvalidString { field: F })?;
                if !matches!(dst, Val::Str(_)) {
                    *dst = template(vt);
                }
                let Val::Str(s) = dst else {
                    unreachable!("a string")
                };
                s.clear();
                s.push_str(text);
            } else {
                if !matches!(dst, Val::Bytes(_)) {
                    *dst = template(vt);
                }
                let Val::Bytes(b) = dst else {
                    unreachable!("binary")
                };
                if e.partial() {
                    r.binary_reuse(e.bits as usize, b, F)?;
                    // The rest of its last byte, under
                    // binary-span:whole-bytes (incomplete 6): unused bits.
                    if e.pad > 0 {
                        r.pad(e.pad as usize, F)?;
                    }
                } else if e.dyn_bits {
                    // A size in bits, laid out as binary-span says where
                    // it isn't whole bytes (incomplete 6).
                    r.binary_reuse(n, b, F)?;
                    r.binary_span(n, e.dyn_span as u8, F)?;
                } else {
                    r.bytes_reuse(n, b, F)?;
                }
            }
            Ok(())
        }
        Encoding::String(e) => {
            let sp = match &e.dyn_ {
                Some(d) => spec(e).sized(size_of(d, vals, inner)?),
                None => spec(e),
            };
            if vt.kind == "bool" {
                pk::read_string_into(
                    r,
                    &sp,
                    &mut bufs.wire,
                    &mut bufs.text,
                    F,
                )?;
                *dst = if bufs.text == vt.one_string {
                    Val::Bool(true)
                } else if bufs.text == vt.zero_string {
                    Val::Bool(false)
                } else {
                    return Err(PacketError::OutOfRange { field: F });
                };
                return Ok(());
            }
            if matches!(vt.kind.as_str(), "int" | "float") {
                // A number held as text (number-text:decimal-text).
                pk::read_string_into(
                    r,
                    &sp,
                    &mut bufs.wire,
                    &mut bufs.text,
                    F,
                )?;
                let text = bufs.text.as_bytes();
                *dst = if vt.kind == "float" {
                    Val::Float(pk::float_from_text(text, F)?)
                } else {
                    let bits = vt.width_bits() as u32;
                    Val::Int(pk::int_from_text(text, bits, vt.signed(), F)?)
                };
                return Ok(());
            }
            if !matches!(dst, Val::Str(_)) {
                *dst = template(vt);
            }
            let Val::Str(s) = dst else {
                unreachable!("a string")
            };
            pk::read_string_into(r, &sp, &mut bufs.wire, s, F)
        }
        Encoding::Xform(e) => {
            // The decoding algorithm says how much it takes of the rest.
            let raw = match &e.dyn_ {
                Some(d) => Some(size_of(d, vals, inner)?),
                None if e.rest => None,
                None => Some(e.raw as usize),
            };
            if e.time {
                let t = call_hook(
                    &e.decode,
                    &e.decode_inputs,
                    vals,
                    r,
                    pick!(TimeFromIn),
                    |r, g, i| {
                        r.time_from_with(Some(|d: &[u8]| g(i, d)), raw, F)
                    },
                    |r| Ok(r.time_from(time_from(&e.decode, vals)?.f, raw, F)),
                )??;
                *dst = Val::Float(if (e.scale, e.offset) == (1.0, 0.0) {
                    t
                } else {
                    t * e.scale + e.offset
                });
                return Ok(());
            }
            if !matches!(dst, Val::Bytes(_)) {
                *dst = template(vt);
            }
            let Val::Bytes(b) = dst else {
                unreachable!("binary")
            };
            b.clear();
            b.resize(e.cap.max(0) as usize, 0);
            // Failing to find the function returns before the storage
            // is emptied.
            let got = call_hook(
                &e.decode,
                &e.decode_inputs,
                vals,
                (r, &mut b[..]),
                pick!(BinaryFromIn),
                |(r, o), g, i| {
                    let f = |d: &[u8], o: &mut [u8]| g(i, d, o);
                    r.binary_from_by(Some(f), raw, o, F)
                },
                |(r, o)| {
                    let f = binary_from(&e.decode, vals)?;
                    Ok(r.binary_from(f.f, raw, o, F))
                },
            )?;
            match got {
                Ok(n) => {
                    b.truncate(n);
                    Ok(())
                }
                Err(x) => {
                    b.clear();
                    Err(x)
                }
            }
        }
    }
}

/// Reads an aggregate's members into its storage.
///
/// # Arguments
///
/// * `r`     - The reader.
/// * `e`     - The aggregate's encoding.
/// * `dst`   - Its storage, an aggregate of its type.
/// * `vals`  - The values of the packet so far, which sizes come from.
/// * `inner` - The members of the aggregate the aggregate is in, if any.
/// * `bufs`  - Storage the decoding reuses.
///
/// # Errors
///
/// The runtime's, or Mismatch if a repeated container's own criteria
/// don't hold.
fn read_members(
    r: &mut BitReader<'_>,
    e: &crate::model::AggregateEnc,
    dst: &mut Val,
    vals: &dyn Look,
    inner: Inner<'_>,
    bufs: &mut Bufs,
) -> pk::Result<()> {
    let Val::Agg(ms) = dst else {
        unreachable!("an aggregate")
    };
    // Each member's size may come from those before it.
    for (i, m) in e.members.iter().enumerate() {
        let (done, rest) = ms.split_at_mut(i);
        let me = Inner {
            members: &e.members,
            vals: done,
            outer: Some(&inner),
        };
        // A member encoding may fill in is there when decoded.
        let x = match &mut rest[0] {
            Val::Maybe(b, p) if m.fill.is_some() => {
                *p = true;
                &mut **b
            }
            x => x,
        };
        read_into(r, &m.vtype, x, vals, me, bufs)?;
    }
    copy_checks(e, dst, vals)
}

/// Puts a wide integer into a value's storage, in the room it has.
///
/// # Arguments
///
/// * `dst` - The storage.
/// * `x`   - The integer.
pub(crate) fn put_big(dst: &mut Val, x: crate::dynxtce::wide::WideInt) {
    unraw(dst);
    // Storage for a wide integer is made with its room when the mission
    // is set up, so that this never allocates.
    debug_assert!(
        matches!(dst, Val::Big(_)),
        "a wide integer's storage is made at setup"
    );
    match dst {
        Val::Big(b) => **b = x,
        _ => *dst = Val::Big(Box::new(x)),
    }
}

/// Makes storage that holds a raw value in the room for a wide integer
/// hold an engineering value again, `Big`, in the same room, so that
/// nothing is allocated. Other storage is left as it is.
///
/// # Arguments
///
/// * `dst` - The storage.
fn unraw(dst: &mut Val) {
    if let Val::RawBig(_) = dst {
        if let Val::RawBig(b) = std::mem::replace(dst, Val::Bool(false)) {
            *dst = Val::Big(b);
        }
    }
}

/// Puts the raw value of an integer encoding, which is written as it is,
/// into a value's storage: into the room for a wide integer that setup
/// made for the engineering value, if it has one, so that nothing is
/// allocated, and otherwise as an ordinary integer.
///
/// # Arguments
///
/// * `dst` - The storage.
/// * `x`   - The raw value.
pub(crate) fn put_raw_int(dst: &mut Val, x: crate::dynxtce::wide::WideInt) {
    match std::mem::replace(dst, Val::Bool(false)) {
        Val::Big(mut b) | Val::RawBig(mut b) => {
            *b = x;
            *dst = Val::RawBig(b);
        }
        _ => {
            *dst = match crate::dynxtce::wide::to_i128(&x) {
                Some(i) => Val::RawInt(i),
                // An unsigned 128-bit raw value of 2^127 or more, for a
                // value whose engineering value has no room for a wide
                // integer, is held unboxed too, so that nothing is
                // allocated.
                None => match crate::dynxtce::wide::to_u128(&x) {
                    Some(u) => Val::RawU128(u),
                    // Neither an i128 nor a u128, which no wide integer
                    // the codec makes is: kept as it is, so that writing
                    // it refuses it as out of range.
                    None => Val::RawBig(Box::new(x)),
                },
            }
        }
    }
}

/// Puts an integer into a value's storage: into the room for a wide
/// integer made at setup if the type holds more than 64 bits, so that
/// this never allocates, and as an ordinary integer otherwise.
///
/// # Arguments
///
/// * `dst` - The storage.
/// * `vt`  - The value's type.
/// * `x`   - The integer.
fn put_int(dst: &mut Val, vt: &VType, x: i128) {
    if vt.wide() {
        put_big(dst, crate::dynxtce::wide::from_i128(x));
    } else {
        *dst = Val::Int(x);
    }
}

/// Reads back an integer field the encoding has already written, such as
/// a checksum field once its check has filled it in. A field of more
/// than 64 bits holds its value in the 64 bits the writer's `be_or_le`
/// put it in, the low ones of a big-endian field or the first of a
/// little-endian one, with zeros in the rest.
///
/// # Arguments
///
/// * `w`    - What the encoding wrote.
/// * `at`   - The field's position in bits.
/// * `bits` - Its size in bits.
/// * `le`   - Whether it is little endian, in whole bytes.
///
/// # Returns
///
/// Its value.
fn read_back(w: &BitWriter<'_>, at: usize, bits: u32, le: bool) -> u64 {
    match (bits > 64, le) {
        (false, _) => w.read_back(at, bits, le),
        (true, true) => w.read_back(at, 64, true),
        (true, false) => w.read_back(at + (bits - 64) as usize, 64, false),
    }
}

/// Takes away the room of the string and binary values, in storage,
/// that have as much as a value with no largest size of its own, so that
/// they grow as they need.
///
/// # Arguments
///
/// * `v`    - The storage.
/// * `room` - The room the maximum field size gives such values, in bytes.
fn lean(v: &mut Val, room: usize) {
    match v {
        Val::Str(t) if t.capacity() >= room => *t = String::new(),
        Val::Bytes(b) if b.capacity() >= room => *b = Vec::new(),
        Val::Agg(es) | Val::Arr(es, _) => {
            for e in es {
                lean(e, room);
            }
        }
        Val::Maybe(b, _) => lean(b, room),
        _ => {}
    }
}

/// Says whether a value of a type may need storage to grow after it is
/// made: whether it holds an array whose count has no largest value.
/// Binding a packet's fields never leaves one.
///
/// # Arguments
///
/// * `vt` - The type.
///
/// # Returns
///
/// Whether it may.
pub(crate) fn grows(vt: &VType) -> bool {
    match &vt.enc {
        Encoding::Aggregate(e) => e.members.iter().any(|m| grows(&m.vtype)),
        Encoding::Array(e) => {
            let open = matches!(&e.count, Count::Dyn(d) if d.max <= 0);
            (e.shape.is_empty() && open) || grows(&e.elem)
        }
        _ => false,
    }
}

/// Says whether a size or count is given by a value outside the value
/// it sizes, still unbound, as in a parameter type read alone.
///
/// # Arguments
///
/// * `c` - The size or count.
///
/// # Returns
///
/// Whether it is.
fn outside(c: Option<&DynSize>) -> bool {
    c.is_some_and(|d| {
        d.local.is_none() && d.lookup.is_none() && d.member.is_none()
    })
}

/// Says whether a value of a type has a size or count given by a value
/// outside it, which a value decoded or encoded alone doesn't have.
///
/// # Arguments
///
/// * `vt` - The type.
///
/// # Returns
///
/// Whether it has.
pub(crate) fn sized_outside(vt: &VType) -> bool {
    /// Gives a count's DynSize, if it has one.
    ///
    /// # Arguments
    ///
    /// * `c` - The count.
    ///
    /// # Returns
    ///
    /// The DynSize, or `None` for a fixed count.
    fn dyn_of(c: &Count) -> Option<&DynSize> {
        match c {
            Count::Dyn(d) => Some(d),
            Count::Int(_) => None,
        }
    }
    match &vt.enc {
        Encoding::Aggregate(e) => {
            e.members.iter().any(|m| sized_outside(&m.vtype))
        }
        Encoding::Array(e) => {
            outside(dyn_of(&e.count))
                || outside(dyn_of(&e.gap))
                || sized_outside(&e.elem)
        }
        Encoding::String(e) => outside(e.dyn_.as_ref()),
        Encoding::Binary(e) => outside(e.dyn_.as_ref()),
        _ => false,
    }
}

/// Makes storage for a value of a type, with the room its largest value
/// needs: a string's or binary value's most bytes, and an array's most
/// elements.
///
/// # Arguments
///
/// * `vt` - The type.
///
/// # Returns
///
/// The storage, holding a value of the type.
pub fn template(vt: &VType) -> Val {
    match &vt.enc {
        Encoding::Aggregate(e) => Val::Agg(
            e.members
                .iter()
                .map(|m| {
                    let mut v = template(&m.vtype);
                    // What a copy is fixed at, which it always holds.
                    if let Some(f) = &m.fixed {
                        lit_assign(&mut v, &m.vtype, &f.value);
                    }
                    if m.optional {
                        v = Val::Maybe(Box::new(v), false);
                    }
                    v
                })
                .collect(),
        ),
        Encoding::Array(e) => {
            let most = e.max_count().max(0) as usize;
            Val::Arr((0..most).map(|_| template(&e.elem)).collect(), 0)
        }
        _ => match vt.kind.as_str() {
            "string" => Val::Str(String::with_capacity(str_cap(vt))),
            "binary" => Val::Bytes(Vec::with_capacity(bytes_cap(vt))),
            "float" => Val::Float(0.0),
            "enum" if vt.wide() => {
                Val::Big(Box::new(crate::dynxtce::wide::from_i128(0)))
            }
            "enum" => Val::Enum(0),
            "bool" => Val::Bool(false),
            _ if vt.wide() => {
                Val::Big(Box::new(crate::dynxtce::wide::from_i128(0)))
            }
            _ => Val::Int(0),
        },
    }
}

/// Gives the most bytes a binary value of a type holds.
///
/// # Arguments
///
/// * `vt` - The type.
///
/// # Returns
///
/// The bytes.
pub fn bytes_cap(vt: &VType) -> usize {
    match &vt.enc {
        Encoding::Binary(e) => e.bytes() as usize,
        Encoding::Xform(e) => e.cap.max(0) as usize,
        _ => 0,
    }
}

/// Gives the most bytes of UTF-8 a string field's storage must hold, as
/// the code generated for a mission gives it room for.
///
/// # Arguments
///
/// * `vt` - The type of a string field, or of a boolean encoded as a
///          string, or of a string encoded as binary.
///
/// # Returns
///
/// The bytes.
pub fn str_cap(vt: &VType) -> usize {
    let e = match &vt.enc {
        Encoding::String(e) => e,
        Encoding::Binary(e) => return (e.bits / 8).max(0) as usize,
        _ => return 0,
    };
    let wire = (match (e.fixed_bits, &e.dyn_) {
        (Some(f), None) => f,
        _ => e.max_bits,
    } / 8)
        .max(0) as usize;
    match e.charset.as_str() {
        "UTF-8" | "US-ASCII" => crate::text::wire_cap(vt).max(0) as usize,
        "ISO-8859-1" => 2 * wire,
        "Windows-1252" => 3 * wire,
        cs if cs.contains("16") => (3 * wire).div_ceil(2),
        _ => wire,
    }
}

/// Gives the values of a packet being decoded or encoded, by the number
/// of the Local that holds each.
pub trait Look {
    /// Gives a value.
    ///
    /// # Arguments
    ///
    /// * `id` - The number of its Local.
    ///
    /// # Returns
    ///
    /// The value, or `None` if it is absent.
    fn val(&self, id: i64) -> Option<&Val>;

    /// Gives the raw value a value keeps beside the one it holds, for a
    /// comparison with `useCalibratedValue` false (see [`Local::raw`]).
    ///
    /// # Arguments
    ///
    /// * `id` - The number of its Local.
    ///
    /// # Returns
    ///
    /// The raw value, or `None` if it is absent or none is kept.
    fn raw(&self, id: i64) -> Option<&Val>;

    /// Gives the functions the application has supplied.
    ///
    /// # Returns
    ///
    /// The functions.
    fn hooks(&self) -> &HookTable;

    /// Gives how the plan of the packet or value being decoded or encoded
    /// rounds, and which values it refuses.
    ///
    /// # Returns
    ///
    /// The rules.
    fn rules(&self) -> Rules;

    /// Gives the records of the mission's model, which the values'
    /// nodes are read from.
    ///
    /// # Returns
    ///
    /// The records.
    #[inline]
    fn recs(&self) -> &Records {
        self.hooks().recs()
    }

    /// Notes the first algorithm input packing refused, a value set raw
    /// that no engineering value of its type gives, so that the error can
    /// name the input and the value; values that keep no such note
    /// forget it.
    ///
    /// # Arguments
    ///
    /// * `f` - What was refused.
    fn refuse(&self, f: RawFault) {
        let _ = f;
    }

    /// Notes the first value read from the current value table that the
    /// table had no value of, where a comparison of it fails the packet
    /// (`--resolve-open no-value-yet-decode:packet-error`), so that the
    /// error can name its parameter; values that keep no such note
    /// forget it.
    ///
    /// # Arguments
    ///
    /// * `id` - The number of its Local.
    fn note_unset(&self, id: i64) {
        let _ = id;
    }

    /// Notes the first custom algorithm whose function reported that it
    /// can't answer (a criterion's, giving a `CriterionFailed`), so that
    /// the error can name it; values that keep no such note forget it.
    ///
    /// # Arguments
    ///
    /// * `hook` - The index of its hook among the model's hooks.
    fn note_hook(&self, hook: usize) {
        let _ = hook;
    }

    /// Says whether packing waives a criterion: an ArgumentAssignment's,
    /// whose argument a block's step gives a value of its own under
    /// `--resolve-open block-step-override:step` (undefined 60). A waived
    /// criterion holds whatever the values; values that keep no waivers
    /// waive none.
    ///
    /// # Arguments
    ///
    /// * `criterion` - The criterion's place among the model's criteria.
    ///
    /// # Returns
    ///
    /// Whether it is waived.
    fn waived(&self, criterion: usize) -> bool {
        let _ = criterion;
        false
    }
}

/// A criterion that packing waives (see [`Look::waived`]): an
/// ArgumentAssignment's, whose argument a block's step gives a value of
/// its own under `--resolve-open block-step-override:step` (undefined
/// 60).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Waiver {
    /// The criterion's place among the model's criteria.
    pub criterion: usize,
    /// The number of the Local whose value it fixes, which packing leaves
    /// as the program set it.
    pub local: i64,
    /// The Local's slot, which isn't checked against what the criterion
    /// fixes.
    pub slot: usize,
}

/// An algorithm input that packing refused: it reads the engineering
/// value of a value the program set raw, and no engineering value of the
/// value's type gives that raw value.
#[derive(Debug, Clone, PartialEq)]
pub struct RawFault {
    /// The number of the Local of the field it read.
    pub field: i64,
    /// The place of the scalar it read among all the field's scalars.
    pub at: usize,
    /// Its place among the field's slots; `None` for a scalar with none.
    pub slot: Option<usize>,
    /// The index of the algorithm's hook among the model's hooks.
    pub hook: usize,
    /// The input's place among the algorithm's inputs, from 0.
    pub input: usize,
    /// The raw value.
    pub got: crate::dynxtce::api::Shown,
    /// Why no engineering value gives it.
    pub why: PacketError,
}

/// The values of a packet being decoded or encoded, by the number of the
/// Local that holds each, in storage made once for the mission and
/// reused: each value keeps the room its type's largest value needs.
#[derive(Debug, Clone)]
pub struct Values {
    /// Each Local's value, or what it last held.
    v: Vec<Val>,
    /// Whether each Local has a value in this packet.
    here: Vec<bool>,
    /// The raw value each Local keeps beside its value, when a comparison
    /// reads it, or what it last kept: an integer or a float, or an
    /// integer of more than 64 bits or an aggregate or array of raw values
    /// keeping the room [`Values::room_for_raws`] made for it.
    kept: Vec<Val>,
    /// Whether each Local keeps a raw value in this packet.
    has_raw: Vec<bool>,
    /// The functions the application has supplied, which criteria,
    /// checksums and transforms call.
    hooks: HookTable,
    /// How values are rounded, and which are refused, as
    /// [`Plan::rules`] says for the packet or value being decoded or
    /// encoded.
    rules: Rules,
    /// The first algorithm input packing refused, as [`Look::refuse`]
    /// notes it; set once, from a shared reference, and so a OnceLock,
    /// which can be shared between threads.
    refused: std::sync::OnceLock<RawFault>,
    /// The number of the Local of the first value read from the current
    /// value table that the table had no value of, where a comparison
    /// of it fails the packet, as [`Look::note_unset`] notes it; set
    /// once, from a shared reference, and so a OnceLock.
    unset: std::sync::OnceLock<i64>,
    /// The index of the hook of the first custom algorithm whose function
    /// reported that it can't answer, as [`Look::note_hook`] notes it;
    /// set once, from a shared reference, and so a OnceLock.
    failed_hook: std::sync::OnceLock<usize>,
    /// The criteria packing waives, as [`Look::waived`] says: empty but
    /// while a block's step is packed.
    waived: Vec<Waiver>,
}

/// Copies storage, keeping the room each string, binary value and array
/// has: a clone keeps only what it holds.
///
/// # Arguments
///
/// * `v` - The storage.
///
/// # Returns
///
/// A copy with the same room.
pub fn fresh(v: &Val) -> Val {
    match v {
        Val::Str(s) => {
            let mut c = String::with_capacity(s.capacity());
            c.push_str(s);
            Val::Str(c)
        }
        Val::Bytes(b) => {
            let mut c = Vec::with_capacity(b.capacity());
            c.extend_from_slice(b);
            Val::Bytes(c)
        }
        Val::Agg(ms) => Val::Agg(ms.iter().map(fresh).collect()),
        Val::Arr(es, n) => Val::Arr(es.iter().map(fresh).collect(), *n),
        Val::Maybe(b, p) => Val::Maybe(Box::new(fresh(b)), *p),
        x => x.clone(),
    }
}

/// Fills the storage of a copy of a repeated container with the values
/// its entries decoded.
///
/// # Arguments
///
/// * `dst`    - The copy's storage, an aggregate.
/// * `fields` - Where each of its members is among the values.
/// * `vals`   - The values.
/// * `recs`   - The records of the model.
fn gather(dst: &mut Val, fields: &[CopyField], vals: &Values, recs: &Records) {
    let Val::Agg(ms) = dst else {
        unreachable!("a copy is an aggregate")
    };
    for (m, f) in ms.iter_mut().zip(fields) {
        // A member a copy may lack holds a value if its entries gave one.
        let there = match f {
            CopyField::Value(lc) => vals.val(lc.get(recs).id).is_some(),
            CopyField::Members(fs) => fields_there(fs, vals, recs),
        };
        let m = match m {
            Val::Maybe(b, p) => {
                *p = there;
                if !there {
                    continue;
                }
                &mut **b
            }
            m => m,
        };
        match f {
            CopyField::Value(lc) => {
                if let Some(v) = vals.val(lc.get(recs).id) {
                    assign(m, v);
                }
            }
            CopyField::Members(fs) => gather(m, fs, vals, recs),
        }
    }
}

/// Says whether the entries of a copy of a repeated container gave any of
/// the values of some of its members.
///
/// # Arguments
///
/// * `fields` - Where each of the members is among the values.
/// * `vals`   - The values.
/// * `recs`   - The records of the model.
///
/// # Returns
///
/// Whether they gave one.
fn fields_there(fields: &[CopyField], vals: &Values, recs: &Records) -> bool {
    fields.iter().any(|f| match f {
        CopyField::Value(lc) => vals.val(lc.get(recs).id).is_some(),
        CopyField::Members(fs) => fields_there(fs, vals, recs),
    })
}

/// Makes the values of a copy of a repeated container's entries absent,
/// before its entries are decoded, so that none is left from the copy
/// before.
///
/// # Arguments
///
/// * `fields` - Where each of the copy's members is among the values.
/// * `vals`   - The values.
/// * `recs`   - The records of the model.
fn clear_fields(fields: &[CopyField], vals: &mut Values, recs: &Records) {
    for f in fields {
        match f {
            CopyField::Value(lc) => vals.absent(lc.get(recs).id),
            CopyField::Members(fs) => clear_fields(fs, vals, recs),
        }
    }
}

/// Gives the values a copy of a repeated container's entries encode the
/// values of its members.
///
/// # Arguments
///
/// * `src`    - The copy, an aggregate.
/// * `fields` - Where each of its members is among the values.
/// * `vals`   - The values.
/// * `recs`   - The records of the model.
fn scatter(src: &Val, fields: &[CopyField], vals: &mut Values, recs: &Records) {
    let Val::Agg(ms) = src else {
        unreachable!("a copy is an aggregate")
    };
    for (m, f) in ms.iter().zip(fields) {
        // A member the copy lacks: its entries' values are absent.
        let Some(m) = m.held() else {
            clear_fields(std::slice::from_ref(f), vals, recs);
            continue;
        };
        match f {
            CopyField::Value(lc) => {
                let id = lc.get(recs).id;
                let mut x = vals.take(id);
                assign(&mut x, m);
                vals.put(id, x);
            }
            CopyField::Members(fs) => scatter(m, fs, vals, recs),
        }
    }
}

/// Copies a value into storage, keeping the room the storage has, so that
/// copying into room made beforehand doesn't allocate.
///
/// # Arguments
///
/// * `dst` - The storage.
/// * `src` - The value.
pub fn assign(dst: &mut Val, src: &Val) {
    unraw(dst);
    match (dst, src) {
        (Val::Big(d), Val::Big(s)) => **d = **s,
        (Val::Str(d), Val::Str(s)) => {
            d.clear();
            d.push_str(s);
        }
        (Val::Bytes(d), Val::Bytes(s)) => {
            d.clear();
            d.extend_from_slice(s);
        }
        (Val::Agg(d), Val::Agg(s)) if d.len() == s.len() => {
            for (d, s) in d.iter_mut().zip(s) {
                assign(d, s);
            }
        }
        (Val::Maybe(d, dp), Val::Maybe(s, sp)) => {
            *dp = *sp;
            if *sp {
                assign(d, s);
            }
        }
        (Val::Arr(d, dn), Val::Arr(s, sn)) => {
            for (i, s) in s[..*sn].iter().enumerate() {
                match d.get_mut(i) {
                    Some(d) => assign(d, s),
                    None => d.push(s.clone()),
                }
            }
            *dn = *sn;
        }
        (d, s) => *d = s.clone(),
    }
}

impl Values {
    /// Makes storage for values like some others, with the same room.
    ///
    /// # Arguments
    ///
    /// * `v` - Each Local's storage as it starts.
    ///
    /// # Returns
    ///
    /// The storage, every value absent.
    pub fn like(v: &[Val]) -> Self {
        Self::new(v.iter().map(fresh).collect())
    }

    /// Makes storage for values.
    ///
    /// # Arguments
    ///
    /// * `v` - Each Local's value as it starts: one with the room its type's
    ///         largest value needs.
    ///
    /// # Returns
    ///
    /// The storage, every value absent.
    pub fn new(v: Vec<Val>) -> Self {
        let here = vec![false; v.len()];
        let kept = vec![Val::Int(0); v.len()];
        let has_raw = here.clone();
        Values {
            v,
            here,
            kept,
            has_raw,
            hooks: HookTable::default(),
            rules: Rules::default(),
            refused: std::sync::OnceLock::new(),
            unset: std::sync::OnceLock::new(),
            failed_hook: std::sync::OnceLock::new(),
            waived: Vec::new(),
        }
    }

    /// Readies the storage for decoding or encoding a packet or value of
    /// a plan: takes the functions the application has supplied, without
    /// allocating once they have been taken from the same table, and the
    /// plan's rules.
    ///
    /// # Arguments
    ///
    /// * `h`     - The functions.
    /// * `rules` - How values are rounded, and which are refused, as
    ///             [`Plan::rules`] says.
    pub fn prepare(&mut self, h: &HookTable, rules: Rules) {
        self.hooks.copy(h);
        self.rules = rules;
        self.refused.take();
        self.unset.take();
        self.failed_hook.take();
    }

    /// Sets the criteria packing waives (see [`Look::waived`]), replacing
    /// those set before; without allocating when there are none.
    ///
    /// # Arguments
    ///
    /// * `w` - The waived criteria.
    pub fn set_waived(&mut self, w: &[Waiver]) {
        self.waived.clear();
        self.waived.extend_from_slice(w);
    }

    /// Says whether packing leaves a Local's value as the program set it,
    /// rather than writing what a waived criterion fixes.
    ///
    /// # Arguments
    ///
    /// * `id` - The number of the Local.
    ///
    /// # Returns
    ///
    /// Whether it does.
    pub fn waives_local(&self, id: i64) -> bool {
        self.waived.iter().any(|w| w.local == id)
    }

    /// Gives the first algorithm input packing refused since the values
    /// were last readied.
    ///
    /// # Returns
    ///
    /// What was refused, or `None` if nothing was.
    pub(crate) fn refused(&self) -> Option<&RawFault> {
        self.refused.get()
    }

    /// Gives the first value read from the current value table that the
    /// table had no value of, where a comparison of it failed the packet,
    /// since the values were last readied.
    ///
    /// # Returns
    ///
    /// The number of its Local, or `None` if there was none.
    pub(crate) fn unset_read(&self) -> Option<i64> {
        self.unset.get().copied()
    }

    /// Gives the first custom algorithm whose function reported that it
    /// can't answer since the values were last readied.
    ///
    /// # Returns
    ///
    /// The index of its hook among the model's hooks, or `None` if there
    /// was none.
    pub(crate) fn failed_hook(&self) -> Option<usize> {
        self.failed_hook.get().copied()
    }

    /// Takes a value's storage out, to fill it in place.
    ///
    /// # Arguments
    ///
    /// * `id` - The number of its Local.
    ///
    /// # Returns
    ///
    /// The storage, which [`Values::put`] puts back.
    pub fn take(&mut self, id: i64) -> Val {
        std::mem::replace(&mut self.v[id as usize], Val::Bool(false))
    }

    /// Puts a value back, present.
    ///
    /// # Arguments
    ///
    /// * `id` - The number of its Local.
    /// * `x`  - The value.
    pub fn put(&mut self, id: i64, x: Val) {
        self.v[id as usize] = x;
        self.here[id as usize] = true;
    }

    /// Puts a value's storage back, absent, after filling it failed.
    ///
    /// # Arguments
    ///
    /// * `id` - The number of its Local.
    /// * `x`  - The storage.
    pub fn restore(&mut self, id: i64, x: Val) {
        self.v[id as usize] = x;
        self.here[id as usize] = false;
        self.has_raw[id as usize] = false;
    }

    /// Makes a value absent, keeping its storage.
    ///
    /// # Arguments
    ///
    /// * `id` - The number of its Local.
    pub fn absent(&mut self, id: i64) {
        self.here[id as usize] = false;
        self.has_raw[id as usize] = false;
    }

    /// Makes every value absent, keeping their storage.
    pub fn clear(&mut self) {
        self.here.fill(false);
        self.has_raw.fill(false);
    }

    /// Makes every value absent but some, keeping their storage.
    ///
    /// # Arguments
    ///
    /// * `keep` - Whether each value, by the number of its Local, is
    ///            kept as it is.
    pub fn clear_but(&mut self, keep: &[bool]) {
        for ((h, r), k) in self.here.iter_mut().zip(&mut self.has_raw).zip(keep)
        {
            if !k {
                *h = false;
                *r = false;
            }
        }
    }

    /// Keeps a value's raw value beside it, for a comparison with
    /// `useCalibratedValue` false.
    ///
    /// # Arguments
    ///
    /// * `id` - The number of its Local.
    /// * `x`  - The raw value: an integer or a float. One of more than 64
    ///          bits is copied into the room kept for it, which
    ///          [`Values::room_for_raws`] makes.
    pub fn keep(&mut self, id: i64, x: &Val) {
        let i = id as usize;
        assign(&mut self.kept[i], x);
        self.has_raw[i] = true;
    }

    /// Takes the room a value's raw value is kept in out, to fill it in
    /// place.
    ///
    /// # Arguments
    ///
    /// * `id` - The number of its Local.
    ///
    /// # Returns
    ///
    /// The room, which [`Values::put_kept`] puts back.
    pub fn take_kept(&mut self, id: i64) -> Val {
        std::mem::replace(&mut self.kept[id as usize], Val::Bool(false))
    }

    /// Puts the room a value's raw value is kept in back, holding it.
    ///
    /// # Arguments
    ///
    /// * `id` - The number of its Local.
    /// * `x`  - The room, holding the raw value.
    pub fn put_kept(&mut self, id: i64, x: Val) {
        self.kept[id as usize] = x;
        self.has_raw[id as usize] = true;
    }

    /// Keeps the bytes on the wire of data a transform decodes beside it,
    /// in the room [`Values::room_for_raws`] made for them.
    ///
    /// # Arguments
    ///
    /// * `id` - The number of its Local.
    /// * `b`  - The bytes.
    pub fn keep_bytes(&mut self, id: i64, b: &[u8]) {
        let i = id as usize;
        match &mut self.kept[i] {
            Val::Bytes(room) => {
                room.clear();
                room.extend_from_slice(b);
            }
            slot => *slot = Val::Bytes(b.to_vec()),
        }
        self.has_raw[i] = true;
    }

    /// Keeps a value's raw value of more than 64 bits beside it, in the
    /// room [`Values::room_for_raws`] made for it.
    ///
    /// # Arguments
    ///
    /// * `id` - The number of its Local.
    /// * `x`  - The raw value.
    pub fn keep_wide(&mut self, id: i64, x: &crate::dynxtce::wide::WideInt) {
        let i = id as usize;
        match &mut self.kept[i] {
            Val::Big(room) => **room = *x,
            slot => *slot = Val::Big(Box::new(*x)),
        }
        self.has_raw[i] = true;
    }

    /// Makes room beforehand for the raw values Locals keep, so that
    /// keeping one of more than 64 bits, or an aggregate's or array's,
    /// doesn't allocate.
    ///
    /// # Arguments
    ///
    /// * `t` - Each Local's raw value as it starts, as [`Plan`]'s raw
    ///         templates give it.
    pub fn room_for_raws(&mut self, t: &[Val]) {
        for (k, x) in self.kept.iter_mut().zip(t) {
            if let Val::Big(_) | Val::Agg(_) | Val::Arr(..) | Val::Bytes(_) = x
            {
                *k = fresh(x);
            }
        }
    }

    /// Gives a value's storage, whether it is present or not.
    ///
    /// # Arguments
    ///
    /// * `id` - The number of its Local.
    ///
    /// # Returns
    ///
    /// The storage.
    pub fn slot_mut(&mut self, id: i64) -> &mut Val {
        &mut self.v[id as usize]
    }
}

impl Look for Values {
    fn val(&self, id: i64) -> Option<&Val> {
        self.here[id as usize].then(|| &self.v[id as usize])
    }

    fn raw(&self, id: i64) -> Option<&Val> {
        let i = id as usize;
        if self.here[i] && self.has_raw[i] {
            Some(&self.kept[i])
        } else {
            None
        }
    }

    fn hooks(&self) -> &HookTable {
        &self.hooks
    }

    fn rules(&self) -> Rules {
        self.rules
    }

    fn refuse(&self, f: RawFault) {
        // Only the first is kept: it stopped packing.
        let _ = self.refused.set(f);
    }

    fn note_unset(&self, id: i64) {
        // Only the first is kept: it stopped the packet.
        let _ = self.unset.set(id);
    }

    fn note_hook(&self, hook: usize) {
        // Only the first is kept: it stopped the packet.
        let _ = self.failed_hook.set(hook);
    }

    fn waived(&self, criterion: usize) -> bool {
        self.waived.iter().any(|w| w.criterion == criterion)
    }
}

/// Values read with the functions the application has supplied as they
/// are now, rather than as the values took them: a scratch or a store
/// takes the mission's functions when it is made and at each decoding or
/// encoding (see [`Values::prepare`]), and a function the mission is
/// given after that (`Mission::set_algorithm`) must still reach what is
/// asked of those values later, such as their alarms, validity and
/// derived outputs. Only shared references: a scratch given shared is
/// left unchanged, and nothing is allocated.
pub(crate) struct Hooked<'a> {
    /// The values.
    pub(crate) base: &'a dyn Look,
    /// The functions, the mission's own.
    pub(crate) hooks: &'a HookTable,
}

impl Look for Hooked<'_> {
    fn val(&self, id: i64) -> Option<&Val> {
        self.base.val(id)
    }

    fn raw(&self, id: i64) -> Option<&Val> {
        self.base.raw(id)
    }

    fn hooks(&self) -> &HookTable {
        self.hooks
    }

    fn rules(&self) -> Rules {
        self.base.rules()
    }

    fn refuse(&self, f: RawFault) {
        self.base.refuse(f)
    }

    fn note_unset(&self, id: i64) {
        self.base.note_unset(id)
    }

    fn note_hook(&self, hook: usize) {
        self.base.note_hook(hook)
    }

    fn waived(&self, criterion: usize) -> bool {
        self.base.waived(criterion)
    }
}

/// Values with one more: the copy of a repeated container that its own
/// criteria read.
struct With<'a> {
    /// The values.
    base: &'a dyn Look,
    /// The number of the copy's Local.
    id: i64,
    /// The copy.
    v: &'a Val,
}

impl Look for With<'_> {
    fn val(&self, id: i64) -> Option<&Val> {
        if id == self.id {
            Some(self.v)
        } else {
            self.base.val(id)
        }
    }

    fn raw(&self, id: i64) -> Option<&Val> {
        // A copy keeps no raw value: the compiler refuses comparisons of
        // one.
        if id == self.id {
            None
        } else {
            self.base.raw(id)
        }
    }

    fn hooks(&self) -> &HookTable {
        self.base.hooks()
    }

    fn rules(&self) -> Rules {
        self.base.rules()
    }

    fn refuse(&self, f: RawFault) {
        self.base.refuse(f)
    }

    fn note_unset(&self, id: i64) {
        self.base.note_unset(id)
    }

    fn note_hook(&self, hook: usize) {
        self.base.note_hook(hook)
    }

    fn waived(&self, criterion: usize) -> bool {
        self.base.waived(criterion)
    }
}

/// The members of the aggregate being decoded or encoded, and their
/// values, those decoded so far when decoding, with the same of the
/// aggregates that enclose it: a member's size may come from one before
/// it, and under `--match-implementation member-reference:yamcs` from a
/// member of an enclosing aggregate.
#[derive(Clone, Copy)]
struct Inner<'a> {
    /// The aggregate's members.
    members: &'a [Member],
    /// Their values: when decoding, of those decoded so far.
    vals: &'a [Val],
    /// The aggregate that encloses it, if any.
    outer: Option<&'a Inner<'a>>,
}

/// No aggregate: a value of a packet.
const OUTER: Inner<'static> = Inner {
    members: &[],
    vals: &[],
    outer: None,
};

/// Follows member and element steps into a value.
///
/// # Arguments
///
/// * `v`    - The value.
/// * `vt`   - Its type.
/// * `path` - The steps.
///
/// # Returns
///
/// The member or element, and its type.
///
/// # Errors
///
/// BadSize, if an element of an array whose count varies isn't there.
pub(crate) fn reach<'v, 't>(
    v: &'v Val,
    vt: &'t VType,
    path: &[PathStep],
) -> pk::Result<(&'v Val, &'t VType)> {
    let mut v = v;
    let mut vt = vt;
    for s in path {
        match s {
            PathStep::Field(ident) => {
                let Encoding::Aggregate(e) = &vt.enc else {
                    unreachable!("an aggregate")
                };
                let i =
                    e.members.iter().position(|m| &m.ident == ident).unwrap();
                let Val::Agg(ms) = v else {
                    unreachable!("an aggregate value")
                };
                // A member a copy lacks has nothing to reach.
                v = ms[i].held().ok_or(PacketError::Missing { field: F })?;
                vt = &e.members[i].vtype;
            }
            PathStep::Index(ix) => {
                let Encoding::Array(e) = &vt.enc else {
                    unreachable!("an array")
                };
                let Val::Arr(all, used) = v else {
                    unreachable!("an array value")
                };
                let es = &all[..*used];
                let bad = PacketError::BadSize { field: F };
                v = if ix.stride != 0 {
                    // An element of an array whose count varies, in a
                    // dimension of a fixed size.
                    let d = es.len() / ix.per as usize;
                    if d < ix.need as usize {
                        return Err(bad);
                    }
                    es.get(ix.i as usize + ix.stride as usize * d).ok_or(bad)?
                } else {
                    es.get(ix.i as usize).ok_or(bad)?
                };
                vt = &e.elem;
            }
        }
    }
    Ok((v, vt))
}

/// Compares two values with an operator.
///
/// # Arguments
///
/// * `op` - The operator, such as `==`.
/// * `o`  - How the first compares with the second.
///
/// # Returns
///
/// Whether the comparison holds; false for values that don't compare.
fn holds(op: &str, o: Option<std::cmp::Ordering>) -> bool {
    use std::cmp::Ordering::*;
    matches!(
        (op, o),
        ("==", Some(Equal))
            | ("!=", Some(Less | Greater) | None)
            | ("<", Some(Less))
            | ("<=", Some(Less | Equal))
            | (">", Some(Greater))
            | (">=", Some(Greater | Equal))
    )
}

/// Compares a value with a literal of the document.
///
/// # Arguments
///
/// * `v`   - The value.
/// * `vt`  - Its type.
/// * `lit` - The literal.
///
/// # Returns
///
/// How the value compares with it.
fn cmp_lit(v: &Val, vt: &VType, lit: &Lit) -> Option<std::cmp::Ordering> {
    // No arm takes Val::RawInt or Val::RawU128, a raw value the program
    // set, and none needs to: a comparison of a raw value reads the raw
    // value encoding keeps, which kept_raw has made an Int (or a wide
    // Big), and one of the engineering value reads it through eng_view.
    match (v, lit) {
        (Val::Big(a) | Val::RawBig(a), Lit::Int(b)) => {
            Some(crate::dynxtce::wide::cmp_big(a, b))
        }
        (Val::Int(a), Lit::Int(b)) => match b.to_i128() {
            Some(b) => a.partial_cmp(&b),
            // Outside what any value holds: every value is on one side.
            None => Some(if b.sign() == num_bigint::Sign::Minus {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Less
            }),
        },
        (Val::Enum(a), Lit::Int(b)) => match b.to_i64() {
            Some(b) => a.partial_cmp(&b),
            None => Some(if b.sign() == num_bigint::Sign::Minus {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Less
            }),
        },
        (Val::Float(a), Lit::Float(b)) => a.partial_cmp(b),
        (Val::Float(a), Lit::Int(b)) => crate::model::cmp_float_int(*a, b),
        (Val::Bool(a), Lit::Bool(b)) => a.partial_cmp(b),
        (Val::Str(a), Lit::Str(b)) => a.as_str().partial_cmp(b.as_str()),
        (Val::Bytes(a), Lit::Bytes(b)) => a.partial_cmp(b),
        _ => {
            let _ = vt;
            None
        }
    }
}

/// Compares two values of the packet.
///
/// # Arguments
///
/// * `a` - The first.
/// * `b` - The second.
///
/// # Returns
///
/// How the first compares with the second.
fn cmp_vals(a: &Val, b: &Val) -> Option<std::cmp::Ordering> {
    match (a, b) {
        (Val::Int(x), Val::Int(y)) => x.partial_cmp(y),
        (Val::Big(x) | Val::RawBig(x), Val::Big(y) | Val::RawBig(y)) => {
            (**x).partial_cmp(&**y)
        }
        (Val::Big(x) | Val::RawBig(x), Val::Int(y)) => {
            (**x).partial_cmp(&crate::dynxtce::wide::from_i128(*y))
        }
        (Val::Int(x), Val::Big(y) | Val::RawBig(y)) => {
            crate::dynxtce::wide::from_i128(*x).partial_cmp(y)
        }
        (Val::Enum(x), Val::Enum(y)) => x.partial_cmp(y),
        (Val::Float(x), Val::Float(y)) => x.partial_cmp(y),
        (Val::Bool(x), Val::Bool(y)) => x.partial_cmp(y),
        (Val::Str(x), Val::Str(y)) => x.partial_cmp(y),
        (Val::Bytes(x), Val::Bytes(y)) => x.partial_cmp(y),
        _ => None,
    }
}

/// What a walk over items knows of the groups of alternatives among them:
/// which of a group tried in order was taken (`dynamic-match:first`), and
/// where the alternatives of a group laid over one another start and the
/// furthest of those taken ends (`dynamic-match:overlay`).
#[derive(Debug, Default)]
struct Alts {
    /// The group of alternatives tried in order one of which was taken; 0
    /// for none.
    taken: i64,
    /// The group of alternatives laid over one another being walked, where
    /// they start and where the furthest of those taken ends, in bits.
    overlay: Option<(i64, usize, usize)>,
}

impl Alts {
    /// Says whether an alternative is left out because one before it in
    /// its group, tried in order, was taken.
    ///
    /// # Arguments
    ///
    /// * `c` - The alternative.
    ///
    /// # Returns
    ///
    /// Whether it is.
    fn skipped(&self, c: &Cond) -> bool {
        c.choice == Choice::First && c.group == self.taken
    }

    /// Notes that an alternative is taken.
    ///
    /// # Arguments
    ///
    /// * `c` - The alternative.
    fn take(&mut self, c: &Cond) {
        if c.choice == Choice::First {
            self.taken = c.group;
        }
    }

    /// Gives where an alternative laid over others starts, starting its
    /// group where the walk is if it is the group's first.
    ///
    /// # Arguments
    ///
    /// * `c`   - The alternative.
    /// * `pos` - Where the walk is, in bits.
    ///
    /// # Returns
    ///
    /// Where its group starts and where the furthest alternative taken so
    /// far ends, or `None` if it isn't laid over others.
    fn start(&mut self, c: &Cond, pos: usize) -> Option<(usize, usize)> {
        if c.choice != Choice::Overlay {
            return None;
        }
        let (s, far) = match self.overlay {
            Some((g, s, far)) if g == c.group => (s, far),
            _ => (pos, pos),
        };
        self.overlay = Some((c.group, s, far));
        Some((s, far))
    }

    /// Notes where an alternative laid over others ended.
    ///
    /// # Arguments
    ///
    /// * `end` - Where it ended, in bits.
    fn reached(&mut self, end: usize) {
        if let Some((_, _, far)) = &mut self.overlay {
            *far = (*far).max(end);
        }
    }

    /// Ends the group of alternatives laid over one another being walked,
    /// unless the next item is one of them.
    ///
    /// # Arguments
    ///
    /// * `next` - The next item, or `None` after the last.
    ///
    /// # Returns
    ///
    /// The group that ends, and where: the furthest its alternatives
    /// taken reach, for the walk to move to; `None` if no group ends.
    fn ended(&mut self, next: Option<&Item>) -> Option<(i64, usize)> {
        let (g, _, far) = self.overlay?;
        let goes_on = matches!(next, Some(Item::Cond(c))
            if c.choice == Choice::Overlay && c.group == g);
        if goes_on {
            return None;
        }
        self.overlay = None;
        Some((g, far))
    }
}

/// Says whether two decoded values are the same, a float the same as
/// another with the same bits, so that a NaN decoded twice is the same.
///
/// # Arguments
///
/// * `x` - One value.
/// * `y` - The other.
///
/// # Returns
///
/// Whether they are.
fn same_value(x: &Val, y: &Val) -> bool {
    match (x, y) {
        (Val::Float(a), Val::Float(b)) => a.to_bits() == b.to_bits(),
        _ => x == y,
    }
}

/// Says whether all of a condition's criteria hold.
///
/// # Arguments
///
/// * `c`    - The condition.
/// * `vals` - The values of the packet.
///
/// # Returns
///
/// Whether they do.
///
/// # Errors
///
/// As [`term`]'s.
fn cond_holds(c: &Cond, vals: &dyn Look) -> pk::Result<bool> {
    for t in &c.criteria {
        if !term(t, vals)? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Evaluates a criterion or a tree of them.
///
/// # Arguments
///
/// * `t`    - The term.
/// * `vals` - The values of the packet so far.
///
/// # Returns
///
/// Whether it holds. An absent value compares as `--resolve-open
/// absent-compare` says: false, or as C++'s `std::optional` does, less
/// than any value.
///
/// # Errors
///
/// BadSize, if it reads an element that isn't there.
pub(crate) fn term(t: &Term, vals: &dyn Look) -> pk::Result<bool> {
    match t {
        Term::AllOf(a) => {
            for x in &a.get(vals.recs()).terms {
                if !term(x, vals)? {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        Term::AnyOf(a) => {
            for x in &a.get(vals.recs()).terms {
                if term(x, vals)? {
                    return Ok(true);
                }
            }
            Ok(false)
        }
        Term::Custom(c) => {
            let c = c.get(vals.recs());
            let f = vals.hooks().get(c.hook.get(vals.recs()))?;
            match f {
                // One that can't say fails, naming the algorithm.
                Algorithm::Criterion(f) => {
                    with_inputs(&c.hook, &c.inputs, vals, |x| f(x))?.ok_or_else(
                        || {
                            vals.note_hook(c.hook.index());
                            PacketError::CriterionFailed { algorithm: F }
                        },
                    )
                }
                _ => Err(PacketError::NoAlgorithm { name: F }),
            }
        }
        // One a block's step overrides holds: the step's value is sent.
        Term::Criterion(c) if vals.waived(c.index()) => Ok(true),
        Term::Criterion(c) => {
            let c = c.get(vals.recs());
            let l = picked(c.tried(false), vals);
            let o = c.other.map(|_| picked(c.tried(true), vals));
            criterion(c, l, o, vals)
        }
    }
}

/// Gives the path into the value a side of a criterion reads: its own,
/// where the criterion's `copy_paths` give one, else the side's.
///
/// # Arguments
///
/// * `c`     - The criterion.
/// * `l`     - The value, as [`picked`] found it.
/// * `other` - Whether it is the other value's side.
/// * `recs`  - The records of the model.
///
/// # Returns
///
/// The path.
fn path_for<'c>(
    c: &'c Criterion,
    l: &Local,
    other: bool,
    recs: &Records,
) -> &'c [PathStep] {
    match c.copy_paths.iter().find(|(x, _)| x.get(recs).id == l.id) {
        Some((_, p)) => p,
        None if other => &c.other_path,
        None => &c.path,
    }
}

/// Finds the value a side of a criterion reads: the first of its values
/// that the packet holds, or, where it holds none, the last, read as
/// absent (see [`Criterion::fallback`]).
///
/// # Arguments
///
/// * `tried` - The side's values, in the order they are tried.
/// * `vals`  - The values of the packet so far.
///
/// # Returns
///
/// The value's Local.
fn picked(
    tried: impl Iterator<Item = Shared<Local>>,
    vals: &dyn Look,
) -> &Local {
    let fz = vals.recs();
    let mut last = None;
    for l in tried {
        let l = l.get(fz);
        if vals.val(l.id).is_some() {
            return l;
        }
        last = Some(l);
    }
    last.expect("a criterion's side has a value")
}

/// Finds what one side of a criterion compares: the value, or the raw
/// value it keeps, at the criterion's path into it.
///
/// # Arguments
///
/// * `v`    - The value, or the raw value it keeps.
/// * `nav`  - The value's type, whose shape an aggregate's or array's raw
///            values have too.
/// * `vt`   - The type of `v`, or of the raw value compared when `raw`.
/// * `raw`  - Whether the raw value is compared.
/// * `path` - The path into the value.
///
/// # Returns
///
/// What is compared and its type.
///
/// # Errors
///
/// BadSize, if the path reaches an element that isn't there.
pub(crate) fn compared<'v, 't>(
    v: &'v Val,
    nav: &'t VType,
    vt: &'t VType,
    raw: bool,
    path: &[PathStep],
) -> pk::Result<(&'v Val, &'t VType)> {
    if raw && !path.is_empty() {
        Ok((reach(v, nav, path)?.0, vt))
    } else if raw {
        Ok((v, vt))
    } else {
        reach(v, vt, path)
    }
}

/// Evaluates one criterion.
///
/// # Arguments
///
/// * `c`    - The criterion.
/// * `l`    - The value it reads: its Local, or one read in its place.
/// * `o`    - The other value it reads, for a comparison of two.
/// * `vals` - The values of the packet so far.
///
/// # Returns
///
/// Whether it holds.
///
/// # Errors
///
/// BadSize, if it reads an element that isn't there.
fn criterion(
    c: &Criterion,
    l: &Local,
    o: Option<&Local>,
    vals: &dyn Look,
) -> pk::Result<bool> {
    // The value, or the raw value it keeps, and its type.
    let side = |l: &Local, raw: bool, target: &Option<Arc<VType>>| {
        if raw {
            let t = target.clone().expect("a raw value's type");
            (vals.raw(l.id), t)
        } else {
            (vals.val(l.id), l.vt().clone())
        }
    };
    let (v, vt) = side(l, c.raw, &c.target);
    // A value read from the current value table, which has none of it
    // yet: what the condition's no-value-yet point reads it as.
    let unset = |l: &Local, v: Option<&Val>| match (&l.table, v) {
        (Some(t), None) => Some((l.id, t.unset)),
        _ => None,
    };
    let first = unset(l, v).or_else(|| {
        o.and_then(|o| unset(o, side(o, c.other_raw, &c.other_target).0))
    });
    match first {
        Some((_, Unset::False)) => return Ok(false),
        Some((_, Unset::True)) => return Ok(true),
        Some((id, Unset::Error)) => {
            vals.note_unset(id);
            return Err(PacketError::NoValueYet {
                field: F,
                parameter: F,
            });
        }
        Some((_, Unset::Absent)) | None => {}
    }
    if let Some(o) = o {
        let (w, ovt) = side(o, c.other_raw, &c.other_target);
        let (Some(v), Some(w)) = (v, w) else {
            // Absent: false, as absent-compare:false asks, or less than
            // any value and equal to another absent one, as absent-compare
            // optional asks; a value that may be absent is compared with
            // another under one of them only.
            if vals.rules().absent_false {
                return Ok(false);
            }
            return Ok(holds(&c.op, Some(v.is_some().cmp(&w.is_some()))));
        };
        let lp = path_for(c, l, false, vals.recs());
        let op = path_for(c, o, true, vals.recs());
        let (x, xvt) = compared(v, l.vt(), &vt, c.raw, lp)?;
        let (y, yvt) = compared(w, o.vt(), &ovt, c.other_raw, op)?;
        // A raw value a program gave reads as its engineering value,
        // unless the raw value is what is compared.
        let x = if c.raw {
            Cow::Borrowed(x)
        } else {
            eng_view(x, xvt, vals)?
        };
        let y = match c.other_raw {
            true => Cow::Borrowed(y),
            false => eng_view(y, yvt, vals)?,
        };
        return Ok(holds(&c.op, cmp_vals(&x, &y)));
    }
    let Some(v) = v else {
        // Absent: false, as absent-compare:false asks, or less than any
        // value, as absent-compare:absent-lowest and tcsxtce-0 ask.
        return Ok(!vals.rules().absent_false
            && matches!(c.op.as_str(), "!=" | "<" | "<="));
    };
    let lp = path_for(c, l, false, vals.recs());
    let (x, xvt) = compared(v, l.vt(), &vt, c.raw, lp)?;
    let x = if c.raw {
        Cow::Borrowed(x)
    } else {
        eng_view(x, xvt, vals)?
    };
    let lit = c.value.as_ref().expect("a literal");
    Ok(holds(&c.op, cmp_lit(&x, xvt, lit)))
}

/// Checks that one criterion holds.
///
/// # Arguments
///
/// * `plan`      - The plan, which numbers the names errors are about.
/// * `t`         - The criterion.
/// * `i`         - Its place among the node's criteria.
/// * `vals`      - The values of the packet.
/// * `container` - The container it is of, for the error.
///
/// # Errors
///
/// Mismatch, if it doesn't hold.
fn require_term(
    plan: &Plan,
    t: &Term,
    i: usize,
    vals: &dyn Look,
    container: &str,
) -> CodecResult<()> {
    if !term(t, vals).map_err(at(plan, container))? {
        return Err(CodecError {
            error: PacketError::Mismatch {
                container: F,
                criterion: F,
            },
            field: plan.criterion_id(container, i),
            detail: NO_DETAIL,
        });
    }
    Ok(())
}

/// Checks that criteria hold.
///
/// # Arguments
///
/// * `plan`      - The plan, which numbers the names errors are about.
/// * `terms`     - The criteria.
/// * `vals`      - The values of the packet.
/// * `container` - The container they are of, for the error.
/// * `text`      - The criteria as written, for the error.
///
/// # Errors
///
/// Mismatch, if one doesn't hold.
fn require(
    plan: &Plan,
    terms: &[Term],
    vals: &dyn Look,
    container: &str,
    text: &str,
) -> CodecResult<()> {
    for t in terms {
        if !term(t, vals).map_err(at(plan, container))? {
            return Err(CodecError {
                error: PacketError::Mismatch {
                    container: F,
                    criterion: F,
                },
                field: plan.mismatch_id(container, text),
                detail: NO_DETAIL,
            });
        }
    }
    Ok(())
}

// --- checksums ---------------------------------------------------------

/// Gives the runtime's checksum of a check.
///
/// # Arguments
///
/// * `spec` - The check's algorithm.
/// * `vals` - The values of the packet, which carry the functions set.
///
/// # Returns
///
/// The runtime's, and for a custom one, what keeps the application's
/// function installed while it lives.
///
/// # Errors
///
/// NoAlgorithm, for a custom one the application hasn't set.
fn checksum_spec(
    spec: &Spec,
    vals: &dyn Look,
) -> pk::Result<(
    pk::Checksum,
    Option<funcs::Adapted<CustomSum, funcs::ChecksumFn>>,
)> {
    use pk::Checksum as C;
    Ok((
        match spec {
            Spec::Crc(width, poly, init, fin, rd, rr, sr, le) => C::Crc {
                width: *width as u32,
                poly: *poly,
                init: *init,
                final_xor: *fin,
                reflect_data: *rd,
                reflect_remainder: *rr,
                swap_remainder: *sr,
                little_endian: *le,
            },
            Spec::Xor(bits) => C::Xor(*bits as u32),
            Spec::Parity(odd) => C::Parity(*odd),
            Spec::Named(name, bits) => match (name.as_str(), bits) {
                ("sum", Some(b)) => C::Sum(*b as u32),
                ("fletcher", Some(b)) => C::Fletcher(*b as u32),
                ("sum_ones", Some(b)) => C::SumOnes(*b as u32),
                ("fletcher_a_first", Some(b)) => C::FletcherAFirst(*b as u32),
                ("fletcher_le", Some(b)) => C::FletcherLe(*b as u32),
                ("unix_sum", _) => C::UnixSum,
                ("unix_sum_sysv", _) => C::UnixSumSysv,
                ("adler32", _) => C::Adler32,
                ("luhn", _) => C::Luhn,
                ("verhoeff", _) => C::Verhoeff,
                _ => C::Damm,
            },
            Spec::Custom(h) => match vals.hooks().get(h.get(vals.recs()))? {
                Algorithm::Checksum(f) => {
                    let a = funcs::checksum(Some(f));
                    let f = a.f.expect("an adapter");
                    return Ok((C::Custom(f, F), Some(a)));
                }
                _ => return Err(PacketError::NoAlgorithm { name: F }),
            },
        },
        None,
    ))
}

/// The plain function the runtime takes for a custom checksum.
type CustomSum = fn(&[u8], usize, usize) -> Option<u64>;

/// Gives the hook of a check's custom checksum, which [`call_hook`]
/// calls.
///
/// # Arguments
///
/// * `c` - The check.
///
/// # Returns
///
/// The hook, or `None` for a checksum the runtime computes.
fn sum_hook(c: &Check) -> Option<Shared<Hook>> {
    match &c.spec {
        Spec::Custom(h) => Some(*h),
        _ => None,
    }
}

/// Gives the bits a check covers, as the generated code works them out;
/// a check that is `exclude` leaves out its field's bits too, which
/// [`hole`] gives.
///
/// # Arguments
///
/// * `c`     - The check.
/// * `marks` - The position of each Mark.
/// * `pos`   - The position of the check's field, unless it is split
///             into segments.
/// * `end`   - The end of the packet.
///
/// # Returns
///
/// The start and end of the bits.
pub(crate) fn region(
    c: &Check,
    marks: &[usize],
    pos: usize,
    end: usize,
) -> (usize, usize) {
    // A field split into segments is where its first segment is.
    let pos = c.parts.first().map_or(pos, |p| marks[p.mark as usize]);
    let base = if c.start == 0 {
        0
    } else {
        marks[c.start as usize]
    };
    let shifted = c.skip != 0 && !c.from_end;
    let start = if shifted {
        base + c.skip as usize
    } else {
        base
    };
    let last = match c.end {
        Some(m) => marks[m as usize],
        None => end,
    };
    let last = if c.exclude {
        // To the end, less the field (check-span:exclude-field).
        last
    } else if let Some(stop) = c.stop {
        // The bits end before the transformed container with the field.
        marks[stop as usize].saturating_sub(c.stop_back as usize)
    } else if c.late.is_some() {
        // The field is before the bits, which run to the end.
        last
    } else if c.from_end {
        last.saturating_sub(c.skip as usize)
    } else if c.start == 0 && !shifted {
        // The field always follows the packet's start.
        pos
    } else if pos >= start {
        pos
    } else {
        last
    };
    (start, last)
}

/// Gives the bits a check leaves out of those [`region`] gives: its
/// field's, when it is `exclude`, and otherwise none.
///
/// # Arguments
///
/// * `c`    - The check.
/// * `pos`  - The position of its field.
/// * `bits` - The size of its field in bits.
///
/// # Returns
///
/// The first bit left out and how many are.
fn hole(c: &Check, pos: usize, bits: u32) -> (usize, usize) {
    if c.exclude {
        (pos, bits as usize)
    } else {
        (0, 0)
    }
}

/// Checks that one copy of a repeated container meets the container's
/// own criteria.
///
/// # Arguments
///
/// * `e`    - The aggregate of the copy, which holds the criteria.
/// * `copy` - The copy.
/// * `vals` - The values of the packet.
///
/// # Errors
///
/// Mismatch, if a criterion doesn't hold.
fn copy_checks(
    e: &crate::model::AggregateEnc,
    copy: &Val,
    vals: &dyn Look,
) -> pk::Result<()> {
    if copy_failing(e, copy, vals).is_some() {
        return Err(PacketError::Mismatch {
            container: F,
            criterion: F,
        });
    }
    if e.checks.is_empty() {
        return Ok(());
    }
    let this = e.this.as_ref().expect("the copy's own Local");
    let with = With {
        base: vals,
        id: this.get(vals.recs()).id,
        v: copy,
    };
    for r in &e.checks {
        for t in &r.criteria {
            if !term(t, &with)? {
                return Err(PacketError::Mismatch {
                    container: F,
                    criterion: F,
                });
            }
        }
    }
    Ok(())
}

/// Finds the first of a repeated container's own criteria that one copy
/// doesn't meet.
///
/// # Arguments
///
/// * `e`    - The aggregate of the copy, which holds the criteria.
/// * `copy` - The copy.
/// * `vals` - The values of the packet.
///
/// # Returns
///
/// The check and the criterion that fails, with the place of the member
/// it is about if it is one the copy is fixed at, or `None` if all hold
/// or a value they read isn't there, which encoding then reports.
pub(crate) fn copy_failing<'e>(
    e: &'e crate::model::AggregateEnc,
    copy: &Val,
    vals: &dyn Look,
) -> Option<(&'e Require, &'e Term, Option<usize>)> {
    // The members it is fixed at first, as they come first in the copy.
    if let Val::Agg(ms) = copy {
        for (i, (m, x)) in e.members.iter().zip(ms).enumerate() {
            let Some(f) = &m.fixed else {
                continue;
            };
            if !holds("==", cmp_lit(x, &m.vtype, &f.value)) {
                return Some((&f.check, &f.check.criteria[0], Some(i)));
            }
        }
    }
    let this = e.this.as_ref()?;
    let with = With {
        base: vals,
        id: this.get(vals.recs()).id,
        v: copy,
    };
    e.checks.iter().find_map(|r| {
        r.criteria
            .iter()
            .find(|t| matches!(term(t, &with), Ok(false)))
            .map(|t| (r, t, None))
    })
}

/// Gives a member or element of a value, as a path from the value
/// reaches it.
///
/// # Arguments
///
/// * `v`    - The value.
/// * `vt`   - Its type.
/// * `path` - The steps to the member or element.
///
/// # Returns
///
/// The member or element, or `None` if an element isn't there.
pub(crate) fn reach_value<'v>(
    v: &'v Val,
    vt: &VType,
    path: &[PathStep],
) -> Option<&'v Val> {
    reach(v, vt, path).ok().map(|x| x.0)
}

/// What the interpreter knows of a mission before it runs anything, made
/// once: for each node, what it can't run and its length field; for each
/// Local, the storage its values need and its raw type.
#[derive(Debug)]
pub struct Plan {
    /// The name of each field, container, transform and function an error
    /// can be about, by its number; the first is "?", for any other.
    names: Vec<String>,
    /// Each name's number in `names`.
    name_ids: HashMap<String, u32>,
    /// The number of the name of each container's criteria, as
    /// `container: criteria`, by its text, for a Mismatch.
    mismatch_ids: HashMap<String, HashMap<String, u32>>,
    /// The numbers of the names of each node's own criteria, in order, as
    /// `container: criterion`, for a Mismatch.
    criteria_ids: HashMap<String, Vec<u32>>,
    /// The number of the text saying why an entry with an include
    /// condition is left out, for an Excluded about a value inside it: by
    /// the value's Local and the condition's first criterion (see
    /// [`term_key`]).
    excluded_ids: HashMap<(i64, (u8, usize)), u32>,
    /// The number of the text of each include condition that compares an
    /// argument whose entry comes after it, for an Undecodable: by the
    /// condition's first criterion (see [`term_key`]).
    forward_ids: HashMap<(u8, usize), u32>,
    /// The numbers of the texts saying why a value of a group of
    /// alternatives, of an IndirectParameterRefEntry or of the containers
    /// derived from an included abstract one, is left out, for an
    /// Excluded about it: by the group, the text for each alternative
    /// taken, in order, then the one for none taken.
    group_ids: HashMap<i64, Vec<u32>>,
    /// The numbers of the names of each custom algorithm's inputs, as
    /// `input NAME of the algorithm ALGORITHM`, in order, by the index of
    /// its hook among the model's hooks, for a refused input.
    input_ids: HashMap<usize, Vec<u32>>,
    /// The number of the name of each custom algorithm, by the index of
    /// its hook among the model's hooks, for an error naming it.
    hook_ids: HashMap<usize, u32>,
    /// Whether decoding checks that the bits no entry occupies are zero,
    /// as `--resolve-open unused-bits:must-be-zero` asks.
    pub check_unused: bool,
    /// Whether decoding checks that a FixedValueEntry's bits are its
    /// value, as `--resolve-open fixed-value-check:check` asks.
    pub check_fixed: bool,
    /// Whether encoding refuses a value the program gave for an entry
    /// whose include condition doesn't hold, which is left out of the
    /// packet, as `--resolve-open excluded-value:runtime-error`, the
    /// default, asks; `excluded-value:ignore` drops it.
    pub check_excluded: bool,
    /// Whether bytes given after a whole packet are ignored, as
    /// `--resolve-open trailing-data:ignore-trailing` asks, rather than
    /// refused, as `trailing-data:runtime-error`, the default, does.
    pub ignore_trailing: bool,
    /// How decoding picks the packet among the containers or
    /// meta-commands derived from one whose criteria hold, as
    /// `--resolve-open derived-match` reads it.
    pub pick: DerivedPick,
    /// How values are rounded, and which are refused, as `--resolve-open`
    /// chose.
    pub rules: Rules,
    /// One more than the largest number of a Local or Mark.
    size: usize,
    /// Each Local's storage, as it starts.
    templates: Vec<Val>,
    /// For a mission read with dynamic allocations, the room at and above
    /// which a string or binary value has no largest size of its own, so
    /// that its storage starts empty and grows as it needs; `None`, for
    /// one read without, so that it has all that room from the start.
    lean: Option<usize>,
    /// Each calibrated Local's raw type, by its number.
    raw_types: Vec<Option<Arc<VType>>>,
    /// Each calibrated Local's raw storage, as it starts.
    raw_templates: Vec<Val>,
    /// What each node is, by its address.
    nodes: HashMap<usize, NodeInfo>,
    /// The functions the application has supplied.
    hooks: HookTable,
    /// The Mark each transformed container starts at, and the most bytes
    /// of its items.
    transforms: Vec<(usize, usize)>,
    /// The most bytes encoding saves while it lays an alternative over
    /// others (`--resolve-open dynamic-match:overlay`), in any packet; 0 if
    /// none lays any so.
    overlay: usize,
    /// For each group of alternatives laid over one another, by its
    /// number, the values of one parameter that two of them both hold:
    /// where both are decoded they must agree.
    twins: HashMap<i64, Vec<(i64, i64)>>,
    /// The values of each alternative laid over others, for `twins`: the
    /// group, then each value's parameter and local, in the order the
    /// alternatives are found.
    arms: Vec<(i64, Vec<(String, i64)>)>,
    /// Whether each Local, by its number, is a value conditions read from
    /// the current value table (CVT), which the codec copies from the
    /// table before decoding starts and decoding keeps (see
    /// [`Workspace::fed`]).
    table: Vec<bool>,
}

/// What the interpreter knows of a node.
#[derive(Debug, Clone)]
struct NodeInfo {
    /// What its own criteria use that the interpreter can't run, by the
    /// number of its text among the plan's names.
    crit: Option<u32>,
    /// What its own criteria and items, and if it is concrete its checks,
    /// use that the interpreter can't run, numbered so.
    own: Option<u32>,
    /// What it or its bases use that the interpreter can't run, numbered
    /// so.
    all: Option<u32>,
    /// For an abstract node, the number of the text saying no packet is
    /// one, which packing it gives.
    abstract_: Option<u32>,
    /// Whether its packet's last byte, where it isn't whole, holds a value
    /// that fills octets from their least significant bit, so that the
    /// bits after its last entry are the byte's most significant ones,
    /// which `unused-bits:must-be-zero` checks (see `layout::tail_fill`).
    tail_fill: bool,
    /// The first argument the program gives that no entry of its packet
    /// places but an IncludeCondition compares, under `--resolve-open
    /// condition-unplaced-argument:argument-value` (undefined 171), as
    /// the node's `never_held` lists them, found once here so that decoding
    /// allocates nothing to find it; `None` where there is none.
    never_held: Option<Shared<Local>>,
}

/// Calls a function on each Value item among some items, those inside
/// conditions and transforms too.
///
/// # Arguments
///
/// * `items` - The items.
/// * `f`     - The function.
/// * `recs`  - The records of the model.
pub(crate) fn each_value(
    items: &[Item],
    f: &mut dyn FnMut(&Shared<Local>),
    recs: &Records,
) {
    for it in items {
        match it {
            Item::Value(v) => f(&v.local),
            Item::Cond(c) => each_value(&c.items, f, recs),
            Item::Transform(t) => each_value(&t.get(recs).items, f, recs),
            _ => {}
        }
    }
}

/// Gives a key that tells a criterion apart from every other without
/// allocating: its kind and its record's place in its table.
///
/// # Arguments
///
/// * `t` - The criterion.
///
/// # Returns
///
/// The key.
fn term_key(t: &Term) -> (u8, usize) {
    match t {
        Term::Criterion(x) => (0, x.index()),
        Term::Custom(x) => (1, x.index()),
        Term::AllOf(x) => (2, x.index()),
        Term::AnyOf(x) => (3, x.index()),
    }
}

/// Gives the group of alternatives an item is one of.
///
/// # Arguments
///
/// * `it` - The item.
///
/// # Returns
///
/// Its group, or 0 if it is no Cond of a group.
fn group_of(it: &Item) -> i64 {
    match it {
        Item::Cond(c) => c.group,
        _ => 0,
    }
}

impl Plan {
    /// Gives the functions the application has supplied.
    ///
    /// # Returns
    ///
    /// The functions.
    pub(crate) fn hooks(&self) -> &HookTable {
        &self.hooks
    }

    /// Gives the records of the mission's model.
    ///
    /// # Returns
    ///
    /// The records.
    #[inline]
    pub fn recs(&self) -> &Records {
        self.hooks.recs()
    }

    /// Gives the plan the mission's model, once it is made: from then on
    /// the stores and scratches made from the plan share it.
    ///
    /// # Arguments
    ///
    /// * `model` - The model.
    pub(crate) fn set_model(&mut self, model: Arc<Mission>) {
        self.hooks.model = Some(model);
    }

    /// Makes the plan of a mission's nodes.
    ///
    /// # Arguments
    ///
    /// * `nodes`  - Every node of the mission.
    /// * `size`   - One more than the largest number of a Local or Mark.
    /// * `hooks`  - The hooks of the mission's custom algorithms.
    /// * `recs`   - The records of the mission's model.
    /// * `places` - Where each node's definition is, as
    ///              `document N: LINE:COLUMN: `, by the node's index, to
    ///              put before what is said of it; none for one not known.
    ///
    /// # Returns
    ///
    /// The plan.
    pub fn new<'n>(
        nodes: impl Iterator<Item = &'n Shared<Node>>,
        size: usize,
        hooks: &[Shared<Hook>],
        recs: &Records,
        places: &HashMap<usize, String>,
    ) -> Plan {
        let mut index = HashMap::new();
        for h in hooks {
            let n = index.len();
            index.entry(h.get(recs).ident.clone()).or_insert(n);
        }
        let mut p = Plan {
            names: vec!["?".to_string()],
            name_ids: HashMap::new(),
            mismatch_ids: HashMap::new(),
            criteria_ids: HashMap::new(),
            excluded_ids: HashMap::new(),
            forward_ids: HashMap::new(),
            group_ids: HashMap::new(),
            input_ids: HashMap::new(),
            hook_ids: HashMap::new(),
            check_unused: false,
            check_fixed: false,
            check_excluded: true,
            ignore_trailing: false,
            pick: DerivedPick::First,
            rules: Rules::default(),
            size,
            templates: vec![Val::Bool(false); size],
            lean: None,
            raw_types: vec![None; size],
            raw_templates: vec![Val::Bool(false); size],
            nodes: HashMap::new(),
            hooks: HookTable {
                fns: vec![None; index.len()],
                index: Arc::new(index),
                model: None,
            },
            transforms: Vec::new(),
            overlay: 0,
            twins: HashMap::new(),
            arms: Vec::new(),
            table: vec![false; size],
        };
        for h in hooks {
            let hk = h.get(recs);
            let id = p.register(&hk.name);
            p.hook_ids.insert(h.index(), id);
            let ids = hk
                .inputs
                .iter()
                .map(|i| {
                    p.register(&format!(
                        "input {} of the algorithm {}",
                        i.name, hk.name
                    ))
                })
                .collect();
            p.input_ids.insert(h.index(), ids);
        }
        for n in nodes {
            let m = n.get(recs);
            p.register(&m.key);
            let ids = m
                .criteria
                .iter()
                .chain(m.own_criteria.iter())
                .map(|c| p.register(&format!("{}: {}", m.key, c.text(recs))))
                .collect();
            p.criteria_ids.insert(m.key.clone(), ids);
            // An abstract node is refused for what the program asks of
            // it, not for what its definition says: it isn't placed.
            let at = places.get(&n.index()).map_or("", String::as_str);
            let info = NodeInfo {
                never_held: n.never_held(recs).first().copied(),
                crit: m
                    .criteria
                    .iter()
                    .find_map(|t| term_unsupported(t, recs))
                    .map(|w| p.register(&format!("{at}{}: {w}", m.key))),
                own: node_unsupported(n, recs)
                    .map(|w| p.register(&format!("{at}{w}"))),
                all: unsupported(n, recs)
                    .map(|w| p.register(&format!("{at}{w}"))),
                abstract_: m
                    .abstract_
                    .then(|| p.register(&abstract_refusal(&m.key))),
                tail_fill: crate::compile::layout::tail_fill(
                    &n.packet_items(recs),
                    recs,
                ) == Some(true),
            };
            p.nodes.insert(n.index(), info);
            p.register_items(&m.items, recs);
            // And those it has only as the packet, such as the Require
            // that fails one that can't be checked alone (undefined 178).
            p.register_items(&m.own_items, recs);
            // A value whose alarm a monitor can't judge is named, as is an
            // output whose inputs can't be told withheld or not.
            for site in &m.alarms {
                p.register(&site.xtce);
            }
            for alg in &m.algorithms {
                p.register(alg.output_name());
            }
            p.find_arms(&m.items, recs);
            let saved = most_overlay_bytes(&m.items, recs);
            p.overlay = p.overlay.max(saved as usize);
        }
        p.pair_twins();
        p
    }

    /// Says whether a value is one of a parameter that two alternatives
    /// laid over one another both hold, which share the parameter's slots,
    /// as decoding refuses them where they differ.
    ///
    /// # Arguments
    ///
    /// * `id` - The value's local's number.
    ///
    /// # Returns
    ///
    /// Whether it is.
    pub(crate) fn twin(&self, id: i64) -> bool {
        self.twins
            .values()
            .any(|ps| ps.iter().any(|&(a, b)| a == id || b == id))
    }

    /// Finds the alternatives laid over one another among items, in
    /// conditions, transformed data and the copies of repeated containers
    /// too, with the values each holds,
    /// for `pair_twins`.
    ///
    /// # Arguments
    ///
    /// * `items` - The items.
    /// * `recs`  - The records of the model.
    fn find_arms(&mut self, items: &[Item], recs: &Records) {
        for it in items {
            match it {
                Item::Cond(c) => {
                    if c.choice == Choice::Overlay {
                        let vals = walk(&c.items, true, recs)
                            .into_iter()
                            .filter_map(|it| match it {
                                Item::Value(v) => {
                                    let l = v.local.get(recs);
                                    Some((l.key.clone(), l.id))
                                }
                                _ => None,
                            })
                            .collect();
                        self.arms.push((c.group, vals));
                    }
                    self.find_arms(&c.items, recs);
                }
                Item::Transform(t) => self.find_arms(&t.get(recs).items, recs),
                Item::Value(v) => {
                    let vt = v.local.get(recs).vtype.as_deref();
                    if let Some((_, _, b)) = vt.and_then(copy_parts) {
                        self.find_arms(&b.items, recs);
                    }
                }
                _ => {}
            }
        }
    }

    /// Finds, for each group of alternatives laid over one another, the
    /// values of one parameter that two of them both hold, from the
    /// alternatives `find_arms` found, and forgets those.
    fn pair_twins(&mut self) {
        let arms = std::mem::take(&mut self.arms);
        for (i, (g, vals)) in arms.iter().enumerate() {
            for (h, before) in &arms[..i] {
                if h != g {
                    continue;
                }
                for (key, id) in vals {
                    for (k, was) in before {
                        // The same alternative is found again in each
                        // packet that includes it.
                        let pairs = self.twins.entry(*g).or_default();
                        if k == key
                            && was != id
                            && !pairs.contains(&(*was, *id))
                        {
                            pairs.push((*was, *id));
                        }
                    }
                }
            }
        }
    }

    /// Numbers the names errors about some items can be about, and makes
    /// the storage of their values, those of the copies of repeated
    /// containers among them too.
    ///
    /// # Arguments
    ///
    /// * `items` - The items.
    /// * `recs`  - The records of the model.
    fn register_items(&mut self, items: &[Item], recs: &Records) {
        self.register_excluded(items, recs);
        for it in walk(items, true, recs) {
            match it {
                Item::Transform(t) => {
                    let t = t.get(recs);
                    self.register(&t.name);
                    self.transforms
                        .push((t.start as usize, t.cap.max(0) as usize));
                }
                Item::Require(r) => {
                    self.register(&r.container);
                    let id =
                        self.register(&format!("{}: {}", r.container, r.text));
                    self.mismatch_ids
                        .entry(r.container.clone())
                        .or_default()
                        .insert(r.text.clone(), id);
                }
                Item::Fill(f) => {
                    self.register(&f.container);
                }
                Item::Segment(g) => {
                    self.register(&g.get(recs).local.get(recs).name);
                }
                _ => {}
            }
        }
        each_value(
            items,
            &mut |l| {
                let l = l.get(recs);
                self.register(&l.name);
                // What a constant's value, or a member of it, must be,
                // and the member's name, which an error names (undefined
                // 176).
                for c in &l.constant {
                    self.register(&c.name);
                    self.register(&c.expected);
                }
                let vt = l.vt();
                let id = l.id as usize;
                self.templates[id] = template(vt);
                self.register_copy_checks(vt);
                // A repeated container's copies, decoded by their entries.
                if let Some((e, _, body)) = copy_parts(vt) {
                    self.register(&e.elem.key);
                    self.register_items(&body.items, recs);
                }
                // A raw value a comparison reads is read too, as is one
                // that differs from the value: a calibrated value's, or a
                // time's count.
                if keeps_raw(vt) || l.raw.is_some() || !l.raw_members.is_empty()
                {
                    let rt = Arc::new(raw_type(vt));
                    self.raw_templates[id] = template(&rt);
                    self.raw_types[id] = Some(rt);
                }
            },
            recs,
        );
    }

    /// Makes the storage of a value that conditions read from the current
    /// value table (CVT), like the storage of the table's slot it is
    /// copied from, so that copying it allocates nothing; and marks it as
    /// one that decoding keeps when the table fed it (see
    /// [`Workspace::fed`]).
    ///
    /// # Arguments
    ///
    /// * `id`   - The number of its Local.
    /// * `like` - The slot's storage, as it starts.
    /// * `raw`  - Where a condition reads its raw value, the type of the
    ///            slot's raw value and its storage, as it starts.
    pub(crate) fn read_from_table(
        &mut self,
        id: i64,
        like: &Val,
        raw: Option<(Arc<VType>, Val)>,
    ) {
        let i = id as usize;
        self.templates[i] = fresh(like);
        self.table[i] = true;
        if let Some((rt, raw_like)) = raw {
            self.raw_templates[i] = raw_like;
            self.raw_types[i] = Some(rt);
        }
    }

    /// Numbers a name an error can be about, once.
    ///
    /// # Arguments
    ///
    /// * `name` - The name.
    ///
    /// # Returns
    ///
    /// Its number.
    pub fn register(&mut self, name: &str) -> u32 {
        if let Some(&id) = self.name_ids.get(name) {
            return id;
        }
        let id = self.names.len() as u32;
        self.name_ids.insert(name.to_string(), id);
        self.names.push(name.to_string());
        id
    }

    /// Numbers the texts saying why a value given for an entry is left
    /// out of the packet, for an Excluded about it: for each entry with an
    /// include condition, and for each group of alternatives, through the
    /// conditions and transforms among some items; the entries of the
    /// copies of repeated containers are numbered as `register_items`
    /// reaches them.
    ///
    /// # Arguments
    ///
    /// * `items` - The items.
    /// * `recs`  - The records of the model.
    fn register_excluded(&mut self, items: &[Item], recs: &Records) {
        for (i, it) in items.iter().enumerate() {
            match it {
                Item::Cond(c) => {
                    if let (true, Some(t)) = (c.forward, c.criteria.first()) {
                        let id = self.register(&and_text(&c.criteria, recs));
                        self.forward_ids.insert(term_key(t), id);
                    }
                    if let (0, Some(t)) = (c.group, c.criteria.first()) {
                        let id = self.register(&c.chosen_reason(recs));
                        let key = term_key(t);
                        let ids = &mut self.excluded_ids;
                        each_value(
                            &c.items,
                            &mut |l| {
                                ids.insert((l.get(recs).id, key), id);
                            },
                            recs,
                        );
                    }
                    let first = i == 0 || group_of(&items[i - 1]) != c.group;
                    if c.group != 0 && first {
                        let mut ids = Vec::new();
                        for a in items[i..]
                            .iter()
                            .take_while(|a| group_of(a) == c.group)
                        {
                            let Item::Cond(a) = a else { break };
                            ids.push(self.register(&a.chosen_reason(recs)));
                        }
                        if let Some(r) = c.none_reason() {
                            ids.push(self.register(&r));
                        }
                        self.group_ids.insert(c.group, ids);
                    }
                    self.register_excluded(&c.items, recs);
                }
                Item::Transform(t) => {
                    self.register_excluded(&t.get(recs).items, recs)
                }
                _ => {}
            }
        }
    }

    /// Finds the number of the text saying why an entry whose include
    /// condition doesn't hold is left out, without allocating.
    ///
    /// # Arguments
    ///
    /// * `l`    - A value inside the entry.
    /// * `cond` - The include condition's criteria.
    ///
    /// # Returns
    ///
    /// The number, or [`NO_DETAIL`] if there is none.
    pub fn excluded_id(&self, l: &Local, cond: &[Term]) -> u32 {
        cond.first()
            .and_then(|t| self.excluded_ids.get(&(l.id, term_key(t))))
            .copied()
            .unwrap_or(NO_DETAIL)
    }

    /// Finds the number of the text of an include condition that compares
    /// an argument whose entry comes after it, without allocating.
    ///
    /// # Arguments
    ///
    /// * `cond` - The include condition's criteria.
    ///
    /// # Returns
    ///
    /// The number, or [`NO_DETAIL`] if there is none.
    pub fn forward_id(&self, cond: &[Term]) -> u32 {
        cond.first()
            .and_then(|t| self.forward_ids.get(&term_key(t)))
            .copied()
            .unwrap_or(NO_DETAIL)
    }

    /// Finds the number of the text saying why a value of a group of
    /// alternatives is left out, without allocating.
    ///
    /// # Arguments
    ///
    /// * `group` - The group.
    /// * `taken` - The first alternative taken, from 0, or the number of
    ///             alternatives if none was.
    ///
    /// # Returns
    ///
    /// The number, or [`NO_DETAIL`] if there is none.
    pub fn group_id(&self, group: i64, taken: usize) -> u32 {
        self.group_ids
            .get(&group)
            .and_then(|v| v.get(taken))
            .copied()
            .unwrap_or(NO_DETAIL)
    }

    /// Gives the number of the name of a custom algorithm, as
    /// [`Plan::name`] gives it.
    ///
    /// # Arguments
    ///
    /// * `hook` - The index of the algorithm's hook among the model's
    ///            hooks.
    ///
    /// # Returns
    ///
    /// The number; 0, which names "?", for an algorithm not known.
    pub(crate) fn hook_id(&self, hook: usize) -> u32 {
        self.hook_ids.get(&hook).copied().unwrap_or(0)
    }

    /// Gives the number of the name of a custom algorithm's input, as
    /// [`Plan::name`] gives it.
    ///
    /// # Arguments
    ///
    /// * `hook`  - The index of the algorithm's hook among the model's
    ///             hooks.
    /// * `input` - The input's place among its inputs, from 0.
    ///
    /// # Returns
    ///
    /// The number; 0, which names "?", for an input not known.
    pub(crate) fn input_id(&self, hook: usize, input: usize) -> u32 {
        self.input_ids
            .get(&hook)
            .and_then(|ids| ids.get(input))
            .copied()
            .unwrap_or(0)
    }

    /// Numbers the name of a container's criteria as written, as
    /// `container: text`, for a Mismatch or a Requires.
    ///
    /// # Arguments
    ///
    /// * `container` - The container.
    /// * `text`      - The criteria as written.
    ///
    /// # Returns
    ///
    /// The number.
    pub fn register_mismatch(&mut self, container: &str, text: &str) -> u32 {
        let id = self.register(&format!("{container}: {text}"));
        self.mismatch_ids
            .entry(container.to_string())
            .or_default()
            .insert(text.to_string(), id);
        id
    }

    /// Numbers the name of each criterion of a Require alone, as
    /// `container: criterion`, for a Requires error about it.
    ///
    /// # Arguments
    ///
    /// * `r` - The Require.
    pub(crate) fn register_terms(&mut self, r: &Require) {
        for t in &r.criteria {
            if let Term::Criterion(c) = t {
                let text = c.get(self.recs()).text.clone();
                self.register_mismatch(&r.container, &text);
            }
        }
    }

    /// Numbers the name of each criterion alone of the copies of the
    /// repeated containers a type holds, as [`Plan::register_terms`]
    /// does, once the plan has the model.
    ///
    /// # Arguments
    ///
    /// * `vt` - The type.
    pub(crate) fn register_type_terms(&mut self, vt: &VType) {
        match &vt.enc {
            Encoding::Aggregate(e) => {
                for r in &e.checks {
                    self.register_terms(r);
                }
                for m in &e.members {
                    if let Some(f) = &m.fixed {
                        self.register_terms(&f.check);
                    }
                    self.register_type_terms(&m.vtype);
                }
            }
            Encoding::Array(e) => self.register_type_terms(&e.elem),
            _ => {}
        }
    }

    /// Finds the number of the name of a container's criteria that don't
    /// hold, without allocating.
    ///
    /// # Arguments
    ///
    /// * `container` - The container.
    /// * `text`      - The criteria as written.
    ///
    /// # Returns
    ///
    /// The number of `container: text`, or the container's own.
    pub fn mismatch_id(&self, container: &str, text: &str) -> u32 {
        self.mismatch_ids
            .get(container)
            .and_then(|m| m.get(text))
            .copied()
            .unwrap_or_else(|| self.name_id(container))
    }

    /// Finds the number of the name of one of a node's own criteria that
    /// doesn't hold, without allocating.
    ///
    /// # Arguments
    ///
    /// * `container` - The node's key.
    /// * `i`         - The criterion's place among its criteria.
    ///
    /// # Returns
    ///
    /// The number of `container: criterion`, or the container's own.
    pub fn criterion_id(&self, container: &str, i: usize) -> u32 {
        self.criteria_ids
            .get(container)
            .and_then(|v| v.get(i))
            .copied()
            .unwrap_or_else(|| self.name_id(container))
    }

    /// Numbers the names of the criteria of the copies of a repeated
    /// container a type holds, as `container: criteria`, for a Mismatch.
    ///
    /// # Arguments
    ///
    /// * `vt` - The type.
    fn register_copy_checks(&mut self, vt: &VType) {
        match &vt.enc {
            Encoding::Aggregate(e) => {
                let fixed = e.members.iter().filter_map(|m| m.fixed.as_ref());
                for r in e.checks.iter().chain(fixed.map(|f| &f.check)) {
                    self.register(&r.container);
                    self.register_mismatch(&r.container, &r.text);
                }
                for m in &e.members {
                    self.register_copy_checks(&m.vtype);
                }
            }
            Encoding::Array(e) => self.register_copy_checks(&e.elem),
            _ => {}
        }
    }

    /// Finds the number of a name an error is about, without allocating.
    ///
    /// # Arguments
    ///
    /// * `name` - The name.
    ///
    /// # Returns
    ///
    /// Its number, or 0 (`?`) for one the plan doesn't know.
    pub fn name_id(&self, name: &str) -> u32 {
        let id = self.name_ids.get(name).copied();
        debug_assert!(id.is_some(), "an error about an unnumbered name {name}");
        id.unwrap_or(0)
    }

    /// Gives a name by its number.
    ///
    /// # Arguments
    ///
    /// * `id` - The number, as [`Plan::name_id`] gives it.
    ///
    /// # Returns
    ///
    /// The name, or `?` for a number it didn't give.
    pub fn name(&self, id: u32) -> &str {
        self.names.get(id as usize).map_or("?", |n| n.as_str())
    }

    /// Lets the string and binary values with no largest size of their
    /// own, which have the given room or more, start empty and grow as
    /// they need, as a mission read with dynamic allocations does: the
    /// storage made so far gives back its room, and storage made from now
    /// on has none.
    ///
    /// # Arguments
    ///
    /// * `room` - The room, in bytes, the maximum field size gives them.
    pub fn set_lean(&mut self, room: usize) {
        self.lean = Some(room);
        for v in self.templates.iter_mut().chain(&mut self.raw_templates) {
            lean(v, room);
        }
    }

    /// Makes storage for a value of a type, as [`template`] does, but
    /// with no room for a string or binary value with no largest size of
    /// its own, if the mission was read with dynamic allocations.
    ///
    /// # Arguments
    ///
    /// * `vt` - The type.
    ///
    /// # Returns
    ///
    /// The storage.
    pub fn template(&self, vt: &VType) -> Val {
        let mut v = template(vt);
        if let Some(room) = self.lean {
            lean(&mut v, room);
        }
        v
    }

    /// Gives the room to make at the start for bytes that may number as
    /// many as given: none, if the mission was read with dynamic
    /// allocations and they are as many as a value with no largest size
    /// of its own may need, so that they grow as they need instead.
    ///
    /// # Arguments
    ///
    /// * `bytes` - The most bytes.
    ///
    /// # Returns
    ///
    /// The room.
    pub fn room(&self, bytes: usize) -> usize {
        match self.lean {
            Some(room) if bytes >= room => 0,
            _ => bytes,
        }
    }

    /// Gives what the interpreter knows of a node.
    ///
    /// # Arguments
    ///
    /// * `n` - The node, one of the plan's.
    ///
    /// # Returns
    ///
    /// What it knows.
    fn info(&self, n: &Shared<Node>) -> &NodeInfo {
        &self.nodes[&n.index()]
    }

    /// Gives what an abstract node or one of its bases uses, in their own
    /// criteria and items, that the interpreter can't run: what keeps
    /// [`classify`] from starting.
    ///
    /// # Arguments
    ///
    /// * `root` - The node, one of the plan's.
    ///
    /// # Returns
    ///
    /// The number of the first such thing's text, as [`Plan::name`]
    /// gives it, from the node to its last base, or `None`.
    pub fn unsupported_from(&self, root: &Shared<Node>) -> Option<u32> {
        let mut n = Some(*root);
        while let Some(m) = n {
            if let Some(w) = self.info(&m).own {
                return Some(w);
            }
            n = m.get(self.recs()).base;
        }
        None
    }

    /// Gives a calibrated Local's raw type.
    ///
    /// # Arguments
    ///
    /// * `id` - The Local's number.
    ///
    /// # Returns
    ///
    /// The type, or `None` for a Local that isn't calibrated.
    pub fn raw_type(&self, id: i64) -> Option<&Arc<VType>> {
        self.raw_types[id as usize].as_ref()
    }

    /// Adds a hook that no packet calls, such as a stream's.
    ///
    /// # Arguments
    ///
    /// * `ident` - Its name.
    pub fn add_hook(&mut self, ident: &str) {
        let index = Arc::make_mut(&mut self.hooks.index);
        if !index.contains_key(ident) {
            index.insert(ident.to_string(), self.hooks.fns.len());
            self.hooks.fns.push(None);
        }
    }

    /// Gives the function set for a hook.
    ///
    /// # Arguments
    ///
    /// * `ident` - The hook's name.
    ///
    /// # Returns
    ///
    /// The function, or `None` if none is set.
    pub fn hook(&self, ident: &str) -> Option<Algorithm> {
        self.hooks
            .index
            .get(ident)
            .and_then(|&i| self.hooks.fns[i].clone())
    }

    /// Sets the function for a hook.
    ///
    /// # Arguments
    ///
    /// * `ident` - The hook's name in the generated code.
    /// * `f`     - The function.
    ///
    /// # Returns
    ///
    /// Whether the plan has the hook.
    pub fn set_hook(&mut self, ident: &str, f: Algorithm) -> bool {
        match self.hooks.index.get(ident) {
            Some(&i) => {
                self.hooks.fns[i] = Some(f);
                true
            }
            None => false,
        }
    }

    /// Says whether a hook's function is set.
    ///
    /// # Arguments
    ///
    /// * `ident` - The hook's name in the generated code.
    ///
    /// # Returns
    ///
    /// Whether it is.
    pub fn hook_set(&self, ident: &str) -> bool {
        self.hooks
            .index
            .get(ident)
            .is_some_and(|&i| self.hooks.fns[i].is_some())
    }

    /// Says what a packet uses that the interpreter can't run.
    ///
    /// # Arguments
    ///
    /// * `n` - The node, one of the plan's.
    ///
    /// # Returns
    ///
    /// The number of the text saying what it uses, as [`Plan::name`]
    /// gives it, or `None` if it can be decoded and encoded.
    pub fn unsupported(&self, n: &Shared<Node>) -> Option<u32> {
        self.info(n).all
    }

    /// Gives the number of the text saying that a node is abstract, which
    /// no packet is.
    ///
    /// # Arguments
    ///
    /// * `n` - The node, one of the plan's.
    ///
    /// # Returns
    ///
    /// The number, as [`Plan::name`] gives it, or `None` for a concrete
    /// node.
    pub fn abstract_reason(&self, n: &Shared<Node>) -> Option<u32> {
        self.info(n).abstract_
    }
}

/// Words the refusal to pack an abstract container or meta-command as a
/// packet of its own, as `--resolve-open abstract-packet:reject` refuses
/// it (contradictory 61), naming the resolution that packs it.
///
/// # Arguments
///
/// * `key` - The container's or meta-command's key.
///
/// # Returns
///
/// The message, with its settings marked for `setting::render`.
pub(crate) fn abstract_refusal(key: &str) -> String {
    // The settings are marked, for the caller's front end to spell.
    format!(
        "{key} is abstract, and by default tcs-xtce packs no abstract \
         container or meta-command, as the XTCE schema says one is never \
         made a packet of its own, though the Green Book's inheritance \
         example makes one (contradictory 61 in tcs-xtce's XTCE issues): \
         pack one derived from it instead, or give \x01--resolve-open \
         abstract-packet:pack to pack it as a packet of its own entries"
    )
}

/// Storage that decoding and encoding reuse, made once from a plan: the
/// values of a packet and their raw values, the positions of its marks,
/// checksum fields and computed fields, and buffers for strings.
#[derive(Debug, Clone)]
pub struct Workspace {
    /// The values of the packet, by the number of their Locals.
    pub vals: Values,
    /// After decoding ran past the end of the data (Truncated): how many
    /// bytes it needed, at least; 0 otherwise.
    pub wanted: usize,
    /// The raw values of its calibrated values.
    pub raws: Values,
    /// The position of each Mark.
    marks: Vec<usize>,
    /// The position of each checksum field.
    sums: Vec<usize>,
    /// The bits read so far of each value read in segments, or its
    /// encoding when encoding.
    segs: Vec<u64>,
    /// The position of each computed field, when encoding.
    computed: Vec<usize>,
    /// Whether each value is a size or count the packet computes from
    /// what it sizes, when encoding.
    derived: Vec<bool>,
    /// Whether the program gave each of the node's fields its value, when
    /// encoding: it set one of the field's slots, rather than unpacking
    /// filling them, and the packet neither fixes nor works out the
    /// value. Packing sets it, and encoding clears it for a value it
    /// fixes or works out.
    pub given: Vec<bool>,
    /// The first slot of each of the node's fields, which packing sets,
    /// so that encoding tells two entries of one parameter or argument
    /// from two of different ones; `usize::MAX` for a value with no slot.
    pub slot: Vec<usize>,
    /// Whether encoding skips checking a raw value a program gave against
    /// its type's valid ranges: false, unless packing from a store that
    /// skips the check sets it (see [`Rules::skip_raw_range`]).
    pub skip_raw_range: bool,
    /// Whether the values that conditions read from the current value
    /// table (CVT) have been copied in from a table, so that decoding
    /// keeps them when it starts rather than making every value absent:
    /// the codec's `_with` functions set it for one decoding or encoding
    /// and clear it after.
    pub fed: bool,
    /// Buffers for strings.
    bufs: Bufs,
    /// The data of each transformed container, by the Mark it starts at.
    tbufs: Vec<Vec<u8>>,
    /// Where each transformed container starts, when encoding.
    tstart: Vec<usize>,
    /// The bytes of each transformed container's data kept before it was
    /// transformed, when encoding.
    kept: Vec<usize>,
    /// The bits of the alternatives laid so far, which encoding saves
    /// while it lays another over them (`--resolve-open
    /// dynamic-match:overlay`).
    overlay: Vec<u8>,
    /// What the criterion that last failed was about, if one did in the
    /// last decoding or encoding.
    pub fault: Option<Fault>,
}

/// What a criterion that failed in decoding or encoding was about: the
/// value it read and what it was, kept without allocating.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fault {
    /// The number of the Local of the field it read.
    pub field: i64,
    /// The copy it read, for a field holding the copies of a repeated
    /// container.
    pub copy: Option<usize>,
    /// The place of the scalar it read among all the field's scalars, or
    /// the copy's, those of members a copy is fixed at included.
    pub at: usize,
    /// Its place among the field's slots, or the copy's; `None` for a
    /// member a copy is fixed at, which has none.
    pub slot: Option<usize>,
    /// The number of the criterion's name, `container: criterion`.
    pub criterion: u32,
    /// The scalar's value.
    pub got: crate::dynxtce::api::Shown,
}

/// Finds the first of a Require's criteria that doesn't hold, and makes
/// what an error about it says.
///
/// # Arguments
///
/// * `plan` - The plan, which numbers the criterion's name.
/// * `q`    - The Require.
/// * `vals` - The values of the packet.
///
/// # Returns
///
/// The fault, or `None` if each holds or the one that doesn't compares
/// no single value.
fn require_fault(plan: &Plan, q: &Require, vals: &Values) -> Option<Fault> {
    let recs = plan.recs();
    let t = q
        .criteria
        .iter()
        .find(|t| matches!(term(t, vals), Ok(false)))?;
    let Term::Criterion(c) = t else {
        return None;
    };
    let c = c.get(recs);
    let l = picked(c.tried(false), vals);
    let vt = l.vt();
    let path = path_for(c, l, false, recs);
    Some(Fault {
        field: l.id,
        copy: None,
        at: crate::dynxtce::api::scalar_offset(vt, path, true)?,
        slot: crate::dynxtce::api::slot_offset(vt, path),
        criterion: plan.mismatch_id(&q.container, &c.text),
        got: crate::dynxtce::api::shown(
            vals.val(l.id).and_then(|v| reach_value(v, vt, path)),
        ),
    })
}

/// Finds the first copy of a repeated container that doesn't meet the
/// container's own criteria, and makes what an error about it says.
///
/// # Arguments
///
/// * `plan`  - The plan, which numbers the criterion's name.
/// * `field` - The number of the Local holding the copies.
/// * `vt`    - Its type.
/// * `v`     - The copies.
/// * `vals`  - The values of the packet.
///
/// # Returns
///
/// The fault, or `None` if each copy meets them.
pub(crate) fn copy_fault(
    plan: &Plan,
    field: i64,
    vt: &VType,
    v: &Val,
    vals: &Values,
) -> Option<Fault> {
    use crate::dynxtce::api::{member_offset, scalar_offset, shown};
    let (Encoding::Array(e), Val::Arr(es, used)) = (&vt.enc, v) else {
        return None;
    };
    let Encoding::Aggregate(agg) = &e.elem.enc else {
        return None;
    };
    es.iter().take(*used).enumerate().find_map(|(i, copy)| {
        let (r, t, member) = copy_failing(agg, copy, vals)?;
        let Term::Criterion(c) = t else {
            return None;
        };
        let c = c.get(plan.recs());
        let criterion = plan.mismatch_id(&r.container, &c.text);
        Some(match (member, copy) {
            // A member the copy is fixed at, which has no slot.
            (Some(m), Val::Agg(ms)) => Fault {
                field,
                copy: Some(i),
                at: member_offset(agg, m, true),
                slot: None,
                criterion,
                got: shown(ms.get(m)),
            },
            _ => Fault {
                field,
                copy: Some(i),
                at: scalar_offset(&e.elem, &c.path, true)?,
                slot: crate::dynxtce::api::slot_offset(&e.elem, &c.path),
                criterion,
                got: shown(reach_value(copy, &e.elem, &c.path)),
            },
        })
    })
}

impl Workspace {
    /// Makes the storage for a plan's packets.
    ///
    /// # Arguments
    ///
    /// * `p` - The plan.
    ///
    /// # Returns
    ///
    /// The storage.
    pub fn new(p: &Plan) -> Workspace {
        let wire = p
            .templates
            .iter()
            .map(|t| match t {
                Val::Str(s) => s.capacity(),
                _ => 0,
            })
            .max()
            .unwrap_or(0);
        Workspace {
            vals: {
                let mut v = Values::like(&p.templates);
                v.room_for_raws(&p.raw_templates);
                v.hooks = p.hooks.clone();
                v
            },
            raws: Values::like(&p.raw_templates),
            wanted: 0,
            marks: vec![0; p.size],
            sums: vec![0; p.size],
            segs: vec![0; p.size],
            computed: vec![0; p.size],
            derived: vec![false; p.size],
            given: vec![false; p.size],
            slot: vec![usize::MAX; p.size],
            skip_raw_range: false,
            fed: false,
            fault: None,
            bufs: Bufs {
                wire: Vec::with_capacity(4 * wire + 8),
                text: String::with_capacity(4 * wire + 8),
            },
            tbufs: {
                let mut t = vec![Vec::new(); p.size];
                for &(m, cap) in &p.transforms {
                    t[m] = Vec::with_capacity(cap);
                }
                t
            },
            tstart: vec![0; p.size],
            kept: vec![0; p.size],
            overlay: vec![0; p.overlay],
        }
    }
}

/// The state of a decoding.
struct Dec<'d, 'w, 'p> {
    /// The reader.
    r: BitReader<'d>,
    /// The storage.
    ws: &'w mut Workspace,
    /// The plan.
    plan: &'p Plan,
}

impl Dec<'_, '_, '_> {
    /// Gives the position of a Mark.
    ///
    /// # Arguments
    ///
    /// * `m` - The Mark's number; 0 is the packet's start.
    ///
    /// # Returns
    ///
    /// The position.
    fn mark(&self, m: i64) -> usize {
        if m == 0 {
            0
        } else {
            self.ws.marks[m as usize]
        }
    }

    /// Checks that a check's field holds the checksum of what it covers,
    /// if the field is there.
    ///
    /// # Arguments
    ///
    /// * `c` - The check.
    ///
    /// # Errors
    ///
    /// BadChecksum, if it doesn't.
    fn verify(&self, c: &Check) -> CodecResult<()> {
        let l = c.local.get(self.plan.recs());
        let Encoding::Int(e) = &l.vt().enc else {
            unreachable!("an integer")
        };
        if l.optional && self.ws.vals.val(l.id).is_none() {
            // Its field isn't there, and so nothing is checked.
            return Ok(());
        }
        let pos = self.ws.sums[l.id as usize];
        let (start, end) = region(c, &self.ws.marks, pos, self.r.packet_end());
        let (skip, skip_bits) = hole(c, pos, e.bits as u32);
        let x = call_hook(
            &sum_hook(c),
            &c.inputs,
            &self.ws.vals,
            &self.r,
            pick!(ChecksumIn),
            |r, g, i| r.checksum_by(|d, s, e| g(i, d, s, e), start, end, F, F),
            |r| {
                Ok(checksum_spec(&c.spec, &self.ws.vals).and_then(|k| {
                    r.checksum_skip(&k.0, start, end, skip, skip_bits, F)
                }))
            },
        )
        .and_then(|x| x)
        .map_err(at_hook(self.plan, &l.name, sum_hook(c)))?;
        let value = match self.ws.vals.val(l.id) {
            Some(Val::Int(v)) => Some(*v as u64),
            // A wider field holds the value with zeros above it.
            Some(Val::Big(v)) => crate::dynxtce::wide::to_u64(v),
            _ => Some(0),
        };
        if l.vt().wide() {
            if Some(x) != value {
                return Err(at(self.plan, &l.name)(PacketError::BadChecksum {
                    field: F,
                }));
            }
            return Ok(());
        }
        let value = value.unwrap_or(0);
        let mask = if e.bits >= 64 {
            u64::MAX
        } else {
            (1u64 << e.bits) - 1
        };
        if x & mask != value {
            return Err(at(self.plan, &l.name)(PacketError::BadChecksum {
                field: F,
            }));
        }
        Ok(())
    }

    /// Reads one value of the packet into its storage.
    ///
    /// # Arguments
    ///
    /// * `l`         - Its Local.
    /// * `assembled` - The bits of its encoding if it is assembled from
    ///                 segments, or 0.
    ///
    /// # Errors
    ///
    /// The runtime's.
    fn value(&mut self, l: &Local, assembled: i64) -> CodecResult<()> {
        let vt = l.vt();
        let id = l.id;
        if let Some(parts) = copy_parts(vt) {
            return self.copies(l, parts);
        }
        if l.checksum {
            self.ws.sums[id as usize] = self.r.position();
        }
        // A calibrated value's raw value too, from the same bits.
        let mut raw_r = self.r.clone();
        let ws = &mut *self.ws;
        let mut x = ws.vals.take(id);
        let got = if assembled != 0 {
            // Decoded from its segments' bits.
            let mut b = [0u8; 8];
            let mut r = pk::segment_reader(
                &mut b,
                ws.segs[id as usize],
                assembled as u32,
            );
            read_into(&mut r, vt, &mut x, &ws.vals, OUTER, &mut ws.bufs)
        } else {
            read_into(&mut self.r, vt, &mut x, &ws.vals, OUTER, &mut ws.bufs)
        };
        if let Err(e) = got {
            if let PacketError::Mismatch { .. } = e {
                // A copy of a repeated container that breaks its
                // criteria: kept, so that the error can show it.
                ws.fault = copy_fault(self.plan, id, vt, &x, &ws.vals);
                if ws.fault.is_some() {
                    ws.vals.put(id, x);
                    return Err(at(self.plan, &l.name)(e));
                }
            }
            ws.vals.restore(id, x);
            return Err(at(self.plan, &l.name)(e));
        }
        if let Encoding::Xform(_) = vt.enc {
            if l.raw.is_some() {
                // The bytes on the wire, which the transform decoded.
                let (a, b) = (raw_r.position() / 8, self.r.position() / 8);
                ws.vals.keep_bytes(id, &self.r.data()[a..b]);
            }
        } else if let Some(rt) = &self.plan.raw_types[id as usize] {
            let mut raw = ws.raws.take(id);
            let got = if assembled != 0 {
                let mut b = [0u8; 8];
                let mut r = pk::segment_reader(
                    &mut b,
                    ws.segs[id as usize],
                    assembled as u32,
                );
                read_into(&mut r, rt, &mut raw, &ws.vals, OUTER, &mut ws.bufs)
            } else {
                read_into(
                    &mut raw_r,
                    rt,
                    &mut raw,
                    &ws.vals,
                    OUTER,
                    &mut ws.bufs,
                )
            };
            match got {
                Ok(()) => {
                    if l.raw.is_some() || !l.raw_members.is_empty() {
                        // For a comparison of the raw value.
                        ws.vals.keep(id, &raw);
                    }
                    ws.raws.put(id, raw)
                }
                Err(e) => {
                    ws.raws.restore(id, raw);
                    ws.vals.restore(id, x);
                    return Err(at(self.plan, &l.name)(e));
                }
            }
        }
        ws.vals.put(id, x);
        for c in &l.constant {
            self.unchanged(l, c)?;
        }
        Ok(())
    }

    /// Checks that the value just read of a parameter whose
    /// ParameterProperties give dataSource constant, or a member of it
    /// its initialValue gives, is what its current value, its
    /// initialValue, gives it, by their canonical texts, under
    /// `--resolve-open constant-changed:runtime-error` (undefined 176), as
    /// the generated codecs check it, without allocating.
    ///
    /// # Arguments
    ///
    /// * `l` - The parameter's Local.
    /// * `c` - The check: the member, if any, and the canonical text it
    ///         must have.
    ///
    /// # Errors
    ///
    /// Changed, naming the parameter or member and that text, and holding
    /// the start of the text of the packet's value, if they differ.
    fn unchanged(&self, l: &Local, c: &ConstantCheck) -> CodecResult<()> {
        let mut same = pk::SameText::new(&c.expected);
        let part = c.members.iter().try_fold(
            self.ws.vals.val(l.id),
            |v, &j| match v? {
                Val::Agg(ms) => Some(ms.get(j)?.held()),
                _ => None,
            },
        );
        match part.flatten() {
            Some(v) => describe(c.part_type(l.vt()), v, &mut same),
            // Never so, as the value was just read whole: nothing is the
            // expected text.
            None => same.goes_on(),
        }
        let Some(found) = same.changed() else {
            return Ok(());
        };
        Err(CodecError {
            error: PacketError::Changed {
                field: F,
                expected: F,
                found,
            },
            field: self.plan.name_id(&c.name),
            detail: self.plan.name_id(&c.expected),
        })
    }

    /// Reads a list of copies of a repeated container, each by the
    /// copy's entries, into its storage.
    ///
    /// # Arguments
    ///
    /// * `l`     - The list's Local.
    /// * `parts` - Its encoding, as [`copy_parts`] gives it.
    ///
    /// # Errors
    ///
    /// The runtime's, or Mismatch if a copy's criteria don't hold.
    fn copies(
        &mut self,
        l: &Local,
        parts: (&ArrayEnc, &AggregateEnc, &CopyBody),
    ) -> CodecResult<()> {
        let (e, _, _) = parts;
        let n = count_of(&e.count, &self.ws.vals, OUTER)
            .map_err(at(self.plan, &l.name))? as usize;
        let mut x = self.ws.vals.take(l.id);
        if !matches!(x, Val::Arr(..)) {
            x = template(l.vt());
        }
        match self.copies_into(&mut x, n, parts) {
            Ok(()) => {
                self.ws.vals.put(l.id, x);
                Ok(())
            }
            Err(err) => {
                if let PacketError::Mismatch { .. } = err.error {
                    // A copy that breaks its criteria: kept, so that the
                    // error can show it.
                    let ws = &mut *self.ws;
                    ws.fault =
                        copy_fault(self.plan, l.id, l.vt(), &x, &ws.vals);
                    if ws.fault.is_some() {
                        ws.vals.put(l.id, x);
                        return Err(at(self.plan, &l.name)(err.error));
                    }
                }
                self.ws.vals.restore(l.id, x);
                Err(err)
            }
        }
    }

    /// Reads copies of a repeated container into a list's storage.
    ///
    /// # Arguments
    ///
    /// * `x`     - The list's storage.
    /// * `n`     - How many copies.
    /// * `parts` - Its encoding, as [`copy_parts`] gives it.
    ///
    /// # Errors
    ///
    /// As [`Dec::copies`]'.
    fn copies_into(
        &mut self,
        x: &mut Val,
        n: usize,
        parts: (&ArrayEnc, &AggregateEnc, &CopyBody),
    ) -> CodecResult<()> {
        let (e, _, body) = parts;
        let Val::Arr(es, used) = x else {
            unreachable!("a list")
        };
        // Room for the most copies its count allows was made with the
        // storage.
        while es.len() < n {
            es.push(template(&e.elem));
        }
        *used = n;
        let where_ = e.elem.key.as_str();
        for (i, c) in es.iter_mut().take(n).enumerate() {
            if i > 0 && !matches!(e.gap, Count::Int(0)) {
                let gap = count_of(&e.gap, &self.ws.vals, OUTER)
                    .map_err(at(self.plan, where_))?;
                self.r.skip(gap, F).map_err(at(self.plan, where_))?;
            }
            clear_fields(&body.fields, &mut self.ws.vals, self.plan.recs());
            let got = self.items(&body.items, where_);
            gather(c, &body.fields, &self.ws.vals, self.plan.recs());
            if got.is_err() {
                // The copies so far, the last as far as it was read.
                *used = i + 1;
                return got;
            }
        }
        Ok(())
    }

    /// Reads items.
    ///
    /// # Arguments
    ///
    /// * `items`  - The items.
    /// * `where_` - The container they are in, for errors.
    ///
    /// # Errors
    ///
    /// The runtime's, or Mismatch if criteria don't hold.
    fn items(&mut self, items: &[Item], where_: &str) -> CodecResult<()> {
        let mut alts = Alts::default();
        for it in items {
            if let Some((g, far)) = alts.ended(Some(it)) {
                self.overlaid(g, far, where_)?;
            }
            match it {
                Item::Seek(s) => {
                    let off = seek_offset(s, &self.ws.vals)
                        .map_err(at(self.plan, where_))?;
                    match s.from_start {
                        None if s.ahead => {
                            let p = self.r.position();
                            self.r.seek_ahead(p, off, F)
                        }
                        None => self.r.skip(off, F),
                        Some(m) => {
                            let at_ = self.mark(m);
                            if s.ahead {
                                self.r.seek_ahead(at_, off, F)
                            } else {
                                self.r.seek(at_, off, F)
                            }
                        }
                    }
                    .map_err(at(self.plan, where_))?;
                }
                Item::Mark(m) => {
                    self.ws.marks[m.id as usize] = self.r.position()
                }
                Item::Pad(p) => self
                    .r
                    .pad(p.bits as usize, F)
                    .map_err(at(self.plan, where_))?,
                // Each repeat's bits are the entry's, not unused bits; the
                // gaps between them are.
                Item::Fixed(f) => {
                    let (n, gap) = fixed_run(f, &self.ws.vals)
                        .map_err(at(self.plan, where_))?;
                    for i in 0..n {
                        if i != 0 {
                            self.r
                                .pad(gap, F)
                                .map_err(at(self.plan, where_))?;
                        }
                        for (b, v) in f.parts() {
                            let got = self
                                .r
                                .be(b as u32, F)
                                .map_err(at(self.plan, where_))?;
                            if self.plan.check_fixed && got != v {
                                let e = PacketError::InvalidValue { field: F };
                                return Err(at(self.plan, where_)(e));
                            }
                        }
                    }
                }
                // Checked once the checks are.
                Item::Require(q) if q.late => {}
                Item::Require(q) => {
                    let got = require(
                        self.plan,
                        &q.criteria,
                        &self.ws.vals,
                        &q.container,
                        &q.text,
                    );
                    if got.is_err() {
                        self.ws.fault =
                            require_fault(self.plan, q, &self.ws.vals);
                    }
                    got?
                }
                Item::Fill(f) => {
                    let n = count_of(&f.size, &self.ws.vals, OUTER)
                        .map_err(at(self.plan, &f.container))?;
                    let e = self.mark(f.start) + n as usize;
                    // Entries past the size fail, unless the size is only
                    // the least the container takes (size-overrun:
                    // entries-win).
                    if self.r.position() > e && f.fit.bounds() {
                        return Err(at(self.plan, &f.container)(
                            PacketError::BadSize { field: F },
                        ));
                    }
                    // A check pads nothing (union-size:declared-size).
                    if f.fit.pads() {
                        let p = e.saturating_sub(self.r.position());
                        self.r
                            .pad(p, F)
                            .map_err(at(self.plan, &f.container))?;
                    }
                }
                Item::Verify(v) => {
                    self.verify(v.check.get(self.plan.recs()))?
                }
                Item::TailSeek(t) => {
                    let back = tail_back(t, &self.ws.vals)
                        .map_err(at(self.plan, where_))?;
                    // Back over bits already read, unless it may only
                    // go ahead.
                    if t.ahead {
                        self.r.seek_end(back, F)
                    } else {
                        self.r.seek_end_back(back, F)
                    }
                    .map_err(at(self.plan, where_))?;
                }
                // The packet's last bits, which encoding fills with zeros.
                Item::TailPad(t) => {
                    let n = count_of(&t.bits, &self.ws.vals, OUTER)
                        .map_err(at(self.plan, where_))?;
                    self.r.skip(n, F).map_err(at(self.plan, where_))?
                }
                Item::Segment(g) => {
                    let g = g.get(self.plan.recs());
                    let l = g.local.get(self.plan.recs());
                    let bits = self
                        .r
                        .be(g.bits as u32, F)
                        .map_err(at(self.plan, &l.name))?;
                    let part = bits << g.shift;
                    let i = l.id as usize;
                    self.ws.segs[i] = if g.first {
                        part
                    } else {
                        self.ws.segs[i] | part
                    };
                }
                Item::Value(v) => {
                    self.value(v.local.get(self.plan.recs()), v.assembled)?
                }
                Item::Transform(t) => {
                    self.transform(t.get(self.plan.recs()), where_)?
                }
                // Only the first alternative of an ordered group whose
                // criteria hold is there.
                Item::Cond(c) if alts.skipped(c) => {}
                // A condition on an argument decoding hasn't read yet,
                // which only building the command knows (contradictory
                // 79).
                Item::Cond(c) if c.forward => {
                    return Err(CodecError {
                        error: PacketError::Undecodable {
                            container: F,
                            condition: F,
                        },
                        field: self.plan.name_id(where_),
                        detail: self.plan.forward_id(&c.criteria),
                    });
                }
                Item::Cond(c) => {
                    let ok = cond_holds(c, &self.ws.vals)
                        .map_err(at(self.plan, where_))?;
                    let start = alts.start(c, self.r.position());
                    if ok {
                        alts.take(c);
                        if let Some((s, _)) = start {
                            self.r
                                .seek(s, 0, F)
                                .map_err(at(self.plan, where_))?;
                        }
                        self.items(&c.items, where_)?;
                        alts.reached(self.r.position());
                    }
                }
                _ => unreachable!("a supported item"),
            }
        }
        if let Some((g, far)) = alts.ended(None) {
            self.overlaid(g, far, where_)?;
        }
        Ok(())
    }

    /// Ends a group of alternatives laid over one another: checks that
    /// those taken agree on the parameters they both hold, and moves on to
    /// where the furthest of them ends.
    ///
    /// # Arguments
    ///
    /// * `g`      - The group.
    /// * `far`    - Where the furthest taken ends, in bits.
    /// * `where_` - The container they are in, for errors.
    ///
    /// # Errors
    ///
    /// BadOverlay if two hold one parameter with different values.
    fn overlaid(
        &mut self,
        g: i64,
        far: usize,
        where_: &str,
    ) -> CodecResult<()> {
        let pairs = self.plan.twins.get(&g).map_or(&[][..], |p| &p[..]);
        for &(a, b) in pairs {
            let (x, y) = (self.ws.vals.val(a), self.ws.vals.val(b));
            if x.zip(y).is_some_and(|(x, y)| !same_value(x, y)) {
                return Err(PacketError::BadOverlay { container: F })
                    .map_err(at(self.plan, where_));
            }
        }
        self.r.seek(far, 0, F).map_err(at(self.plan, where_))
    }

    /// Reads a transformed container's items from what its decoding
    /// algorithm makes of its bytes.
    ///
    /// # Arguments
    ///
    /// * `t`      - The transformed container.
    /// * `where_` - The container it is in, for errors.
    ///
    /// # Errors
    ///
    /// The runtime's, or Mismatch if criteria don't hold.
    fn transform(&mut self, t: &Transform, where_: &str) -> CodecResult<()> {
        let i = t.start as usize;
        let mut buf = std::mem::take(&mut self.ws.tbufs[i]);
        buf.clear();
        buf.resize(t.cap.max(0) as usize, 0);
        let got = self.transformed(t, &mut buf, where_);
        self.ws.tbufs[i] = buf;
        got
    }

    /// Reads a transformed container's items, its data decoded into a
    /// buffer.
    ///
    /// # Arguments
    ///
    /// * `t`      - The transformed container.
    /// * `buf`    - The buffer, as long as the most bytes of its items.
    /// * `where_` - The container it is in, for errors.
    ///
    /// # Errors
    ///
    /// The runtime's, or Mismatch if criteria don't hold.
    fn transformed(
        &mut self,
        t: &Transform,
        buf: &mut [u8],
        where_: &str,
    ) -> CodecResult<()> {
        let raw = match &t.dyn_ {
            Some(d) => Some(
                size_of(d, &self.ws.vals, OUTER)
                    .map_err(at(self.plan, &t.name))?,
            ),
            None => t.raw.map(|r| r as usize),
        };
        let vals = &self.ws.vals;
        let r = &mut self.r;
        let n = call_hook(
            &t.decode,
            &t.decode_inputs,
            vals,
            (r, &mut *buf),
            pick!(BinaryFromIn),
            |(r, buf), g, i| {
                let f = |d: &[u8], o: &mut [u8]| g(i, d, o);
                r.binary_from_by(Some(f), raw, buf, F)
            },
            |(r, buf)| {
                Ok(binary_from(&t.decode, vals)
                    .and_then(|f| r.binary_from(f.f, raw, buf, F)))
            },
        )
        .and_then(|x| x)
        .map_err(at(self.plan, &t.name))?;
        let mut d = Dec {
            r: BitReader::new(&buf[..n]),
            ws: &mut *self.ws,
            plan: self.plan,
        };
        d.items(&t.items, where_)
    }

    /// Ends the decoding of a concrete packet: its checks.
    ///
    /// # Arguments
    ///
    /// * `n` - The packet.
    ///
    /// # Errors
    ///
    /// BadChecksum, if a check fails.
    fn finish(&self, n: &Shared<Node>) -> CodecResult<()> {
        self.never_holds(n)?;
        for c in &n.get(self.plan.recs()).checks {
            self.verify(c.get(self.plan.recs()))?;
        }
        Ok(())
    }

    /// Fails with Undecodable for a meta-command that has an argument the
    /// program gives that no entry places, which an include condition
    /// compares, under `--resolve-open
    /// condition-unplaced-argument:argument-value` (undefined 171):
    /// decoding never holds its value, even where it never reached the
    /// condition, as the generated codecs fail too.
    ///
    /// # Arguments
    ///
    /// * `n` - The node decoded.
    ///
    /// # Errors
    ///
    /// Undecodable, naming the condition that compares such an argument.
    fn never_holds(&self, n: &Shared<Node>) -> CodecResult<()> {
        let recs = self.plan.recs();
        let Some(lc) = self.plan.info(n).never_held else {
            return Ok(());
        };
        let key = &n.get(recs).key;
        // The condition is in the node that has the argument, or in one
        // derived from it, down to the one decoded.
        let mut cond = None;
        let mut d = Some(*n);
        while let (Some(x), None) = (d, cond) {
            let xm = x.get(recs);
            cond = reading_cond(&xm.items, &lc, recs)
                .or_else(|| reading_cond(&xm.own_items, &lc, recs));
            d = xm.base;
        }
        Err(CodecError {
            error: PacketError::Undecodable {
                container: F,
                condition: F,
            },
            field: self.plan.name_id(key),
            detail: cond
                .map_or(NO_DETAIL, |c| self.plan.forward_id(&c.criteria)),
        })
    }

    /// Reads the entries of a node's bases and then its own, each node's
    /// criteria checked first.
    ///
    /// # Arguments
    ///
    /// * `n` - The node.
    ///
    /// # Errors
    ///
    /// The runtime's, or Mismatch if criteria don't hold.
    fn chain(&mut self, n: &Shared<Node>) -> CodecResult<()> {
        let m = n.get(self.plan.recs());
        if let Some(b) = &m.base {
            self.chain(b)?;
        }
        if m.criteria_after {
            // Criteria on its own entries once they are decoded.
            self.items(&m.items, &m.key)?;
        }
        for (i, c) in m.criteria.iter().enumerate() {
            // One on a checksum field once the checks are verified.
            if !c.reads_check(self.plan.recs()) {
                require_term(self.plan, c, i, &self.ws.vals, &m.key)?;
            }
        }
        if m.criteria_after {
            return Ok(());
        }
        self.items(&m.items, &m.key)
    }

    /// Checks the own_criteria of the node decoded, the assignments that
    /// hold for it but not for every command derived from it.
    ///
    /// # Arguments
    ///
    /// * `n` - The node.
    ///
    /// # Errors
    ///
    /// Mismatch if one doesn't hold.
    fn own(&self, n: &Shared<Node>) -> CodecResult<()> {
        let m = n.get(self.plan.recs());
        let k = m.criteria.len();
        for (i, c) in m.own_criteria.iter().enumerate() {
            require_term(self.plan, c, k + i, &self.ws.vals, &m.key)?;
        }
        Ok(())
    }
}

/// A decoded packet: its node and the bytes it took. Its values are in
/// the workspace it was decoded into.
#[derive(Debug, Clone, Copy)]
pub struct Decoded {
    /// The concrete packet decoded.
    pub node: Shared<Node>,
    /// The bytes it took.
    pub used: usize,
}

/// Gives a calibrated Local's raw type.
///
/// # Arguments
///
/// * `plan` - The plan.
/// * `id`   - The Local's number.
///
/// # Returns
///
/// The type, or `None` for a Local that isn't calibrated.
pub fn raw_type_of(plan: &Plan, id: i64) -> Option<Arc<VType>> {
    plan.raw_type(id).cloned()
}

/// Refuses the bytes given after a whole packet, as `--resolve-open
/// trailing-data:runtime-error` does (undefined 92).
///
/// # Arguments
///
/// * `plan` - The plan.
/// * `key`  - The container or meta-command decoded.
///
/// # Returns
///
/// The error.
pub fn trailing(plan: &Plan, key: &str) -> CodecError {
    at(plan, key)(PacketError::Trailing { container: F })
}

/// Starts a decoding.
///
/// # Arguments
///
/// * `data` - The bytes.
/// * `plan` - The plan.
/// * `ws`   - The storage, whose values are all made absent.
///
/// # Returns
///
/// The decoding.
fn start<'d, 'w, 'p>(
    data: &'d [u8],
    plan: &'p Plan,
    ws: &'w mut Workspace,
) -> Dec<'d, 'w, 'p> {
    if ws.fed {
        // The values read from the table stay, as the table gave them.
        ws.vals.clear_but(&plan.table);
    } else {
        ws.vals.clear();
    }
    ws.raws.clear();
    ws.fault = None;
    ws.vals.prepare(&plan.hooks, plan.rules);
    let mut r = BitReader::new(data);
    r.set_check_unused(plan.check_unused);
    Dec { r, ws, plan }
}

/// Checks that the application has set every function a packet's
/// decoding or encoding calls, as the generated code checks before it
/// starts.
///
/// # Arguments
///
/// * `n`    - The packet.
/// * `plan` - The plan.
///
/// # Errors
///
/// NoAlgorithm, naming the first that isn't set.
fn need_hooks(n: &Node, plan: &Plan) -> CodecResult<()> {
    for h in &n.hooks {
        let h = h.get(plan.recs());
        if !plan.hook_set(&h.ident) {
            return Err(at(plan, &h.name)(PacketError::NoAlgorithm {
                name: F,
            }));
        }
    }
    Ok(())
}

/// Gives the bytes of a packet that has been read, after checking, as
/// `--resolve-open unused-bits:must-be-zero` asks, that the bits no entry
/// occupies are zero, where its layout leaves them: the bits after its
/// last entry in its byte are that byte's most significant ones where the
/// byte holds a value that fills octets from their least significant bit
/// (see `layout::tail_fill`), and its least significant ones otherwise.
///
/// # Arguments
///
/// * `r`    - The reader, which has read the packet.
/// * `plan` - The plan.
/// * `n`    - The packet, one of the plan's.
///
/// # Returns
///
/// The bytes.
///
/// # Errors
///
/// Unused, if one of those bits isn't zero.
fn used_checked(
    r: &BitReader<'_>,
    plan: &Plan,
    n: &Shared<Node>,
) -> pk::Result<usize> {
    if plan.info(n).tail_fill {
        r.used_checked_fill(F)
    } else {
        r.used_checked(F)
    }
}

/// Decodes a concrete packet into a workspace.
///
/// # Arguments
///
/// * `n`    - The packet, which the plan says it can run.
/// * `data` - Its bytes.
/// * `plan` - The plan.
/// * `ws`   - Where its values go.
///
/// # Returns
///
/// The decoded packet.
///
/// # Errors
///
/// The runtime's, or Mismatch if its criteria don't hold.
pub fn decode(
    n: &Shared<Node>,
    data: &[u8],
    plan: &Plan,
    ws: &mut Workspace,
) -> CodecResult<Decoded> {
    need_hooks(n.get(plan.recs()), plan)?;
    let mut d = start(data, plan, ws);
    let got = (|| {
        d.chain(n)?;
        d.items(&n.get(plan.recs()).own_items, &n.get(plan.recs()).key)?;
        d.own(n)?;
        d.finish(n)?;
        check_criteria(plan, n, &d.ws.vals)?;
        used_checked(&d.r, plan, n).map_err(at(plan, &n.get(plan.recs()).key))
    })();
    d.ws.wanted = d.r.wanted();
    Ok(Decoded {
        node: *n,
        used: got?,
    })
}

/// Decodes a packet of an inheritance tree into a workspace: the entries
/// of a node and its bases, then the first child (in document order)
/// whose criteria match, recursively.
///
/// # Arguments
///
/// * `root` - The node to start from: a tree's root, or any node in it.
/// * `data` - The bytes.
/// * `plan` - The plan.
/// * `ws`   - Where its values go.
///
/// # Returns
///
/// The decoded packet, of the concrete node it matched, or the error
/// that decoding gave: NoMatch, if it matches no concrete node, or the
/// runtime's; or, outside both, what the packet leads to that the
/// interpreter can't run yet.
pub fn classify(
    root: &Shared<Node>,
    data: &[u8],
    plan: &Plan,
    ws: &mut Workspace,
) -> Classified {
    if let Some(w) = plan.unsupported_from(root) {
        return Err(w);
    }
    let mut d = start(data, plan, ws);
    let got = match d.chain(root) {
        Err(e) => Ok(Err(e)),
        Ok(()) => dispatch(root, &mut d),
    };
    d.ws.wanted = d.r.wanted();
    got
}

/// Finds the first construct of a node's own criteria and items that the
/// interpreter can't run, and if it is concrete, of its checks.
///
/// # Arguments
///
/// * `n`    - The node.
/// * `recs` - The records of the model.
///
/// # Returns
///
/// What it is, or `None` if it can be run.
fn node_unsupported(n: &Shared<Node>, recs: &Records) -> Option<String> {
    let m = n.get(recs);
    m.criteria
        .iter()
        .chain(m.own_criteria.iter())
        .find_map(|t| term_unsupported(t, recs))
        .or_else(|| items_unsupported(&m.items, recs))
        .map(|w| format!("{}: {w}", m.key))
}

/// Says whether the criteria of a node derived from the one being
/// decoded hold.
///
/// # Arguments
///
/// * `c` - The derived node.
/// * `d` - The decoding.
///
/// # Returns
///
/// Whether they hold, or the error evaluating them gives.
///
/// # Errors
///
/// What the interpreter can't run in them, as [`classify`]'s.
fn derived_holds(
    c: &Shared<Node>,
    d: &mut Dec<'_, '_, '_>,
) -> std::result::Result<CodecResult<bool>, u32> {
    let cm = c.get(d.plan.recs());
    // Its criteria are tested if they can be: a packet it doesn't match
    // never needs what else it has.
    if let Some(w) = d.plan.info(c).crit {
        return Err(w);
    }
    if cm.criteria.iter().any(|t| t.reads_check(d.plan.recs())) {
        // Criteria on a checksum field once the checks hold.
        if let Err(e) = d.finish(c) {
            return Ok(Err(e));
        }
    }
    for t in &cm.criteria {
        match term(t, &d.ws.vals) {
            Ok(true) => {}
            Ok(false) => return Ok(Ok(false)),
            Err(e) => return Ok(Err(at(d.plan, &cm.key)(e))),
        }
    }
    Ok(Ok(true))
}

/// Tries a node derived from the one being decoded: whether its
/// criteria hold, its own entries decoded first where its criteria
/// compare them (`--resolve-open forward-condition:decode-then-test`).
/// Where they were decoded and the criteria don't hold, or `keep` is
/// false, the reader goes back to where it was. Their values stay in the
/// workspace, where nothing reads them: no other node's criteria or
/// entries name them, and unpacking keeps the packet's fields alone.
///
/// # Arguments
///
/// * `c`    - The derived node.
/// * `keep` - Whether entries decoded for criteria that hold are kept.
/// * `d`    - The decoding.
///
/// # Returns
///
/// Whether its criteria hold, and whether its entries are decoded now.
///
/// # Errors
///
/// What the interpreter can't run in them, as [`classify`]'s; or, as
/// [`TRIAL_ERROR`] says, the error decoding its entries gives.
fn trial(
    c: &Shared<Node>,
    keep: bool,
    d: &mut Dec<'_, '_, '_>,
) -> std::result::Result<CodecResult<(bool, bool)>, u32> {
    let cm = c.get(d.plan.recs());
    if !cm.criteria_after {
        return Ok(derived_holds(c, d)?.map(|ok| (ok, false)));
    }
    if let Some(w) = d.plan.info(c).own {
        return Err(w);
    }
    let saved = d.r.clone();
    let held = match d.items(&cm.items, &cm.key) {
        Ok(()) => derived_holds(c, d)?,
        Err(e) => untried(e),
    };
    match held {
        Ok(true) if keep => Ok(Ok((true, true))),
        held => {
            d.r = saved;
            Ok(held.map(|ok| (ok, false)))
        }
    }
}

/// Gives what trying a candidate comes to when decoding its entries
/// fails, as [`TRIAL_ERROR`] chooses: the packet fails, or the candidate
/// doesn't match.
///
/// # Arguments
///
/// * `e` - The error.
///
/// # Returns
///
/// That it doesn't match.
///
/// # Errors
///
/// The error itself, where it fails the packet.
fn untried(e: CodecError) -> CodecResult<bool> {
    match TRIAL_ERROR {
        TrialError::FailsPacket => Err(e),
        TrialError::CountsAsNoMatch => Ok(false),
    }
}

/// Says whether a node derived from one is tried in decoding: one that
/// failed to compile is left out, and so, if `messages` is false, is a
/// Message, and if it is true, anything else.
///
/// # Arguments
///
/// * `c`        - The derived node.
/// * `messages` - Whether Messages are tried, rather than the others.
///
/// # Returns
///
/// Whether it is tried.
fn tried(c: &Node, messages: bool) -> bool {
    c.error.is_none() && c.message == messages
}

/// The deepest candidate found so far under `--resolve-open
/// derived-match:most-derived`.
#[derive(Debug, Clone, Copy, Default)]
struct Best {
    /// How many derivations below the node decoded it is; 0 for none.
    level: usize,
    /// It, if there is one.
    node: Option<Shared<Node>>,
    /// Whether another candidate as deep was found.
    tie: bool,
}

/// Searches the nodes derived from one, under `--resolve-open
/// derived-match:most-derived`, for the deepest whose criteria, and
/// those of each node on the way to it, hold: each is tried with its own
/// entries decoded, and the reader goes back to where it was after each.
/// A candidate is a concrete node whose own_criteria hold too; a Message
/// is not, as Messages are tried after, as with the other readings.
///
/// # Arguments
///
/// * `n`     - The node whose derived ones are searched.
/// * `level` - How many derivations below the node decoded `n` is.
/// * `best`  - The deepest found so far.
/// * `d`     - The decoding.
///
/// # Returns
///
/// Nothing, or the error decoding gives.
///
/// # Errors
///
/// What the interpreter can't run, as [`classify`]'s.
fn deepest(
    n: &Shared<Node>,
    level: usize,
    best: &mut Best,
    d: &mut Dec<'_, '_, '_>,
) -> std::result::Result<CodecResult<()>, u32> {
    let m = n.get(d.plan.recs());
    for c in &m.children {
        let cm = c.get(d.plan.recs());
        if !tried(cm, false) {
            continue;
        }
        let saved = d.r.clone();
        let held = match trial(c, true, d)? {
            Ok((true, false)) => {
                if let Some(w) = d.plan.info(c).own {
                    return Err(w);
                }
                match d.items(&cm.items, &cm.key) {
                    Ok(()) => Ok(true),
                    Err(e) => untried(e),
                }
            }
            got => got.map(|(ok, _)| ok),
        };
        let held = match held {
            Ok(h) => h,
            Err(e) => return Ok(Err(e)),
        };
        if held {
            let mut here = !cm.abstract_;
            for t in &cm.own_criteria {
                if !here {
                    break;
                }
                match term(t, &d.ws.vals) {
                    Ok(ok) => here = ok,
                    Err(e) => return Ok(Err(at(d.plan, &cm.key)(e))),
                }
            }
            if here {
                let lv = level + 1;
                if lv > best.level {
                    *best = Best {
                        level: lv,
                        node: Some(*c),
                        tie: false,
                    };
                } else if lv == best.level {
                    best.tie = true;
                }
            }
            if let Err(e) = deepest(c, level + 1, best, d)? {
                return Ok(Err(e));
            }
        }
        d.r = saved;
    }
    Ok(Ok(()))
}

/// Decodes the packet `--resolve-open derived-match:most-derived` picks
/// below a node: the deepest candidate, its entries and those of the
/// nodes on the way to it decoded again, failing with Ambiguous where two
/// are as deep; with none, the node itself, its Messages tried first.
///
/// # Arguments
///
/// * `n` - The node whose entries are decoded.
/// * `d` - The decoding.
///
/// # Returns
///
/// As [`classify`]'s.
fn most_derived(n: &Shared<Node>, d: &mut Dec<'_, '_, '_>) -> Classified {
    let mut best = Best::default();
    if let Err(e) = deepest(n, 0, &mut best, d)? {
        return Ok(Err(e));
    }
    if best.tie {
        return Ok(Err(CodecError {
            error: PacketError::Ambiguous { container: F },
            field: d.plan.name_id(&n.get(d.plan.recs()).key),
            detail: NO_DETAIL,
        }));
    }
    let Some(b) = best.node else {
        return first(n, true, d);
    };
    // The nodes on the way from n to b, each found from b up, as each
    // node's entries follow its base's.
    let mut at = *n;
    while at != b {
        let mut c = b;
        while c.get(d.plan.recs()).base != Some(at) {
            c = c.get(d.plan.recs()).base.expect("b is derived from n");
        }
        let cm = c.get(d.plan.recs());
        if let Err(e) = d.items(&cm.items, &cm.key) {
            return Ok(Err(e));
        }
        at = c;
    }
    first(&b, true, d)
}

/// Decodes the children of a node, picking as `--resolve-open
/// derived-match` reads it, recursively.
///
/// # Arguments
///
/// * `n` - The node whose entries are decoded.
/// * `d` - The decoding.
///
/// # Returns
///
/// As [`classify`]'s.
fn dispatch(n: &Shared<Node>, d: &mut Dec<'_, '_, '_>) -> Classified {
    match d.plan.pick {
        DerivedPick::MostDerived => most_derived(n, d),
        DerivedPick::First | DerivedPick::RuntimeError => first(n, false, d),
    }
}

/// Decodes the children of a node, picking the first whose criteria
/// match, recursively; under `--resolve-open derived-match:runtime-error`,
/// failing with Ambiguous where those of more than one of the containers
/// or meta-commands derived from it hold. With no match, the node is the
/// packet, or fails with NoMatch if it is abstract.
///
/// # Arguments
///
/// * `n`        - The node whose entries are decoded.
/// * `messages` - Whether only its Messages are tried, as
///                `derived-match:most-derived` does once it has picked
///                `n`; Messages are tried after the others either way.
/// * `d`        - The decoding.
///
/// # Returns
///
/// As [`classify`]'s.
fn first(
    n: &Shared<Node>,
    messages: bool,
    d: &mut Dec<'_, '_, '_>,
) -> Classified {
    let m = n.get(d.plan.recs());
    if d.plan.pick == DerivedPick::RuntimeError && !messages {
        let mut held = 0;
        for c in &m.children {
            if !tried(c.get(d.plan.recs()), false) {
                continue;
            }
            match trial(c, false, d)? {
                Ok((true, _)) => held += 1,
                Ok(_) => {}
                Err(e) => return Ok(Err(e)),
            }
        }
        if held > 1 {
            return Ok(Err(CodecError {
                error: PacketError::Ambiguous { container: F },
                field: d.plan.name_id(&m.key),
                detail: NO_DETAIL,
            }));
        }
    }
    for c in &m.children {
        let cm = c.get(d.plan.recs());
        if cm.error.is_some() || (messages && !cm.message) {
            continue;
        }
        let info = d.plan.info(c);
        let (ok, read) = match trial(c, true, d)? {
            Ok(got) => got,
            Err(e) => return Ok(Err(e)),
        };
        if ok {
            if !read {
                if let Some(w) = info.own {
                    return Err(w);
                }
                if let Err(e) = d.items(&cm.items, &cm.key) {
                    return Ok(Err(e));
                }
            }
            return dispatch(c, d);
        }
    }
    let mut matched = !m.abstract_;
    for t in &m.own_criteria {
        // Assignments that a derived command replaces hold only for
        // this one.
        if !matched {
            break;
        }
        match term(t, &d.ws.vals) {
            Ok(ok) => matched = ok,
            Err(e) => return Ok(Err(at(d.plan, &m.key)(e))),
        }
    }
    if !matched {
        return Ok(Err(CodecError {
            error: PacketError::NoMatch { container: F },
            field: d.plan.name_id(&m.key),
            detail: NO_DETAIL,
        }));
    }
    // What it has only as the packet.
    if let Err(e) = d.items(&m.own_items, &m.key) {
        return Ok(Err(e));
    }
    if let Err(e) = d.finish(n) {
        return Ok(Err(e));
    }
    if let Err(e) = check_criteria(d.plan, n, &d.ws.vals) {
        return Ok(Err(e));
    }
    let used = match used_checked(&d.r, d.plan, n) {
        Ok(u) => u,
        Err(e) => return Ok(Err(at(d.plan, &n.get(d.plan.recs()).key)(e))),
    };
    Ok(Ok(Decoded { node: *n, used }))
}

// --- encoding ----------------------------------------------------------

/// Gives the error for packing a value that has none: `Missing` for one
/// its include condition requires, `Unset` for any other.
///
/// # Arguments
///
/// * `l` - The value's local.
///
/// # Returns
///
/// The error.
fn unset(l: &Local) -> PacketError {
    if l.optional {
        PacketError::Missing { field: F }
    } else {
        PacketError::Unset { field: F }
    }
}

/// Checks a string against the characters its type's
/// SizeRangeInCharacters allows and the pattern its restrictionPattern
/// gives, as decoding and encoding both do.
///
/// # Arguments
///
/// * `vt` - The type.
/// * `v`  - The value.
///
/// # Errors
///
/// OutOfRange, if it has fewer or more characters (Unicode code points),
/// or doesn't match the pattern.
pub(crate) fn check_chars(vt: &VType, v: &Val) -> pk::Result<()> {
    match v {
        Val::Str(s) if !chars_allowed(vt, s) => {
            Err(PacketError::OutOfRange { field: F })
        }
        _ => Ok(()),
    }
}

/// Tells whether a string has a number of characters its type's
/// SizeRangeInCharacters allows, and matches the pattern its
/// restrictionPattern gives; any string does where it gives neither.
///
/// # Arguments
///
/// * `vt` - The string's type.
/// * `s`  - The string.
///
/// # Returns
///
/// Whether its count of characters (Unicode code points) is in range and
/// it matches the pattern.
pub(crate) fn chars_allowed(vt: &VType, s: &str) -> bool {
    vt.chars
        .is_none_or(|(lo, hi)| (lo..=hi).contains(&(s.chars().count() as i64)))
        && vt.pattern.as_ref().is_none_or(|d| {
            pk::dfa_accepts(&d.starts, &d.trans, &d.accept, s.as_bytes())
        })
}

/// Holds a float value at single precision where its type asks it, as
/// `--resolve-open float-type-size:type-size` reads a sizeInBits of 32,
/// written or left to its default (ambiguous 25), as decoding and
/// encoding both do: rounded to the nearest 32-bit IEEE 754 value, ties
/// to even.
///
/// # Arguments
///
/// * `vt` - The type.
/// * `v`  - The value, rounded in place.
///
/// # Errors
///
/// OutOfRange, if it is finite and beyond a 32-bit float's range.
fn single(vt: &VType, v: &mut Val) -> pk::Result<()> {
    if let (true, Val::Float(x)) = (vt.single, &mut *v) {
        *x = pk::float_fit(*x, 32, F)? as f32 as f64;
    }
    Ok(())
}

/// Checks a value against its type's valid ranges, as encoding does.
///
/// # Arguments
///
/// * `vt` - The type.
/// * `v`  - The value.
///
/// # Errors
///
/// OutOfRange, if it lies in none of them.
pub(crate) fn check_valid(vt: &VType, v: &Val) -> pk::Result<()> {
    if vt.valid.is_empty() || !(vt.kind == "int" || vt.kind == "float") {
        return Ok(());
    }
    // Whole bounds come only from an integer type's ValidRange (a float
    // type's are xs:double, Num::Float), whose values aren't floats; and
    // they are at most 128 bits, far inside a double's range. to_f64
    // never fails, so the NaN is never used.
    let num = |n: &Num| match n {
        Num::Int(i) => i.to_f64().unwrap_or(f64::NAN),
        Num::Float(x) => *x,
    };
    let int = |n: &Num| match n {
        Num::Int(i) => i.to_i128().unwrap_or(0),
        Num::Float(x) => *x as i128,
    };
    // How a wide value compares with a bound.
    let big = |x: &crate::dynxtce::wide::WideInt, n: &Num| match n {
        Num::Int(i) => crate::dynxtce::wide::cmp_big(x, i),
        Num::Float(f) => x.cmp(&crate::dynxtce::wide::from_i128(*f as i128)),
    };
    // Whether a wide value lies in a band.
    let in_big = |b: &crate::model::Band, x: &crate::dynxtce::wide::WideInt| {
        use std::cmp::Ordering::{Greater, Less};
        b.lo.as_ref().is_none_or(|lo| big(x, lo) != Less)
            && b.hi.as_ref().is_none_or(|hi| big(x, hi) != Greater)
    };
    let ok = vt.valid.iter().any(|b| match v {
        // A raw value a program gave, for a type with no calibrator, whose
        // raw value is its engineering value, is checked as one.
        Val::Big(x) | Val::RawBig(x) => in_big(b, x),
        Val::RawU128(u) => in_big(b, &crate::dynxtce::wide::from_u128(*u)),
        Val::RawInt(x) if vt.wide() => {
            in_big(b, &crate::dynxtce::wide::from_i128(*x))
        }
        Val::Int(x) | Val::RawInt(x) => {
            b.lo.as_ref().is_none_or(|lo| int(lo) <= *x)
                && b.hi.as_ref().is_none_or(|hi| *x <= int(hi))
        }
        Val::Float(x) | Val::RawFloat(x) => pk::in_band(
            *x,
            b.lo.as_ref().map(num),
            b.lo_incl,
            b.hi.as_ref().map(num),
            b.hi_incl,
        ),
        _ => true,
    });
    if ok {
        Ok(())
    } else {
        Err(PacketError::OutOfRange { field: F })
    }
}

/// Checks a raw value a program gave, which packing writes as it is,
/// against its type's valid ranges, as encoding checks an engineering
/// value: against the ranges `--resolve-open valid-range-domain:raw`
/// applies to the raw value; for a type with no calibrator, whose raw
/// value is its engineering value, against its ranges; and for a
/// calibrated type whose ranges apply to the calibrated value, against
/// them, through its calibrator, as decoding the same bits would
/// calibrate and round it, where `vals` is given. Without `vals`, as when
/// a value is set, outside any packet, a calibrated value is left for
/// packing to check, since a calibrator may read the packet's other
/// values.
///
/// # Arguments
///
/// * `vt`   - The value's type: its engineering type, not its raw one.
/// * `v`    - The raw value: an integer or a float, held as a raw value
///            (`RawInt`, `RawBig`, `RawU128`, `RawFloat`), as packing
///            holds it, or as a plain one, as a store holds it.
/// * `vals` - The values of the packet, which a calibrator reads, with
///            a value held as a raw one; `None` outside a packet.
///
/// # Errors
///
/// OutOfRange, if the value, or its calibrated value, lies in none of
/// the ranges that apply to it; as calibrating or rounding it fails, as
/// decoding the same bits would.
pub(crate) fn check_raw_valid(
    vt: &VType,
    v: &Val,
    vals: Option<&dyn Look>,
) -> pk::Result<()> {
    use crate::dynxtce::wide;
    let f = match v {
        Val::Int(i) | Val::RawInt(i) => *i as f64,
        Val::RawU128(u) => *u as f64,
        Val::Big(b) | Val::RawBig(b) => wide::to_f64(b),
        Val::Float(x) | Val::RawFloat(x) => *x,
        _ => return Ok(()),
    };
    if !vt.valid_raw.is_empty() {
        // Under valid-range-domain:raw: the ranges are the raw value's.
        return check_raw(vt, f);
    }
    if vt.valid.is_empty() {
        return Ok(());
    }
    if vt.calibrator.is_none() {
        // Its raw value is its engineering value: an integer encoding's
        // value of a float type is checked as a float.
        return match vt.kind.as_str() {
            "float" => check_valid(vt, &Val::Float(f)),
            _ => check_valid(vt, v),
        };
    }
    let Some(vals) = vals else {
        return Ok(());
    };
    // The calibrated value, as decoding the same bits gives it; packing
    // holds the raw value as one, which eng_of_raw takes.
    match eng_of_raw(vt, v, vals)? {
        Some(e) => check_valid(vt, &e),
        None => Ok(()),
    }
}

/// Writes one value.
///
/// # Arguments
///
/// * `w`     - The writer.
/// * `vt`    - Its type.
/// * `v`     - The value.
/// * `vals`  - The values of the packet so far, which sizes come from.
/// * `inner` - The members of the aggregate the value is in, which a member's
///             size may come from.
///
/// # Errors
///
/// OutOfRange, if it doesn't fit its type; NotInvertible, if its
/// calibrator can't be inverted; BadSize, if an array or binary value
/// isn't its size.
fn write_val(
    w: &mut BitWriter<'_>,
    vt: &VType,
    v: &Val,
    vals: &dyn Look,
    inner: Inner<'_>,
) -> pk::Result<()> {
    if let Val::RawInt(_)
    | Val::RawBig(_)
    | Val::RawU128(_)
    | Val::RawFloat(_) = v
    {
        // Written as it is: checked against its type's valid ranges,
        // unless the store skips that check, and against its encoding.
        if !vals.rules().skip_raw_range {
            check_raw_valid(vt, v, Some(vals))?;
        }
        return write_raw(w, vt, v, vals.rules());
    }
    // A float held at single precision is rounded first, and checked as
    // it is encoded; a float's value is copied without allocating.
    let held;
    let v = if vt.single {
        let mut x = v.clone();
        single(vt, &mut x)?;
        held = x;
        &held
    } else {
        v
    };
    check_valid(vt, v)?;
    check_chars(vt, v)?;
    if !vals.rules().accept_unlisted {
        check_listed(vt, v)?;
    }
    write_unchecked(w, vt, v, vals, inner)
}

/// Writes a lone value, outside any packet.
///
/// # Arguments
///
/// * `w`    - The writer.
/// * `vt`   - Its type.
/// * `v`    - The value.
/// * `vals` - The functions the application has supplied, and no values.
///
/// # Errors
///
/// As [`write_val`]'s.
pub(crate) fn write_value(
    w: &mut BitWriter<'_>,
    vt: &VType,
    v: &Val,
    vals: &Values,
) -> pk::Result<()> {
    write_val(w, vt, v, vals, OUTER)
}

/// Writes a raw value as it is, as its encoding holds it: not
/// calibrated, and checked against the encoding (the caller,
/// [`write_val`], checks it against the type's valid ranges).
///
/// # Arguments
///
/// * `w`     - The writer.
/// * `vt`    - The value's type.
/// * `v`     - The raw value: `RawInt`, `RawBig` or `RawU128` for an
///             integer encoding, `RawFloat` for a float encoding.
/// * `rules` - The rules, which say whether a float too large for its
///             encoding is refused (undefined 98).
///
/// # Errors
///
/// OutOfRange, if the encoding can't hold it.
fn write_raw(
    w: &mut BitWriter<'_>,
    vt: &VType,
    v: &Val,
    rules: Rules,
) -> pk::Result<()> {
    let bad = PacketError::OutOfRange { field: F };
    let int = match v {
        Val::RawInt(x) => Some(crate::dynxtce::wide::from_i128(*x)),
        Val::RawBig(x) => Some(**x),
        Val::RawU128(x) => Some(crate::dynxtce::wide::from_u128(*x)),
        _ => None,
    };
    match (&vt.enc, int, v) {
        (Encoding::Int(e), Some(x), _) if e.bits > 64 => {
            let signed = int_enc(vt) != IntEncoding::Unsigned;
            let mut ob = [0u8; crate::dynxtce::wide::MAX_BYTES];
            let w_ = wide_form(vt, e, &mut ob, signed);
            crate::dynxtce::wide::write(w, w_, &x)
        }
        (Encoding::Int(e), Some(x), _) => {
            let x = crate::dynxtce::wide::to_i128(&x)
                .ok_or(PacketError::OutOfRange { field: F })?;
            let bits = e.bits as u32;
            let enc = int_enc(vt);
            let mut raw = if enc == IntEncoding::Unsigned {
                pk::from_unsigned(u64::try_from(x).map_err(|_| bad)?, bits, F)?
            } else {
                pk::from_signed(
                    i64::try_from(x).map_err(|_| bad)?,
                    bits,
                    enc,
                    F,
                )?
            };
            if let Some(packed) = bcd(&e.encoding) {
                raw = pk::bcd_encode(raw, bits, packed, F)?;
            }
            raw_write(w, e.bits, &e.order, e.lsb, raw as u128)?;
            Ok(())
        }
        (Encoding::Float(e), _, Val::RawFloat(x)) => {
            fit(e, *x, rules)?;
            let raw = if e.fmt == "IEEE754" && (e.bits == 32 || e.bits == 64) {
                pk::float_to_raw(*x, e.bits as u32) as u128
            } else {
                let r = pk::float_encode(
                    float_format(&e.fmt),
                    e.bits as u32,
                    *x,
                    F,
                )?;
                if e.bits > 64 {
                    r
                } else {
                    r as u64 as u128
                }
            };
            raw_write(w, e.bits, &e.order, e.lsb, raw)?;
            Ok(())
        }
        _ => Err(bad),
    }
}

/// Says whether a type, or one inside it, has a raw value that decoding
/// keeps apart from its value: a calibrated type, whose raw value is what
/// its encoding held before its calibrator; an absolute or relative time
/// held in an integer or float encoding, whose raw value is the count
/// that encoding held, an integer or a float, rather than the seconds
/// that are its value (a time whose units, scale or offset adjust that
/// count has them as its calibrator); and a float held in an integer
/// encoding, whose raw value is that integer, which a float can't give
/// exactly past 2^53. A boolean's or enumeration's raw value is its
/// value's integer, or a boolean's string, which `raw_view` gives without
/// it.
///
/// # Arguments
///
/// * `vt` - The type.
///
/// # Returns
///
/// Whether it has.
pub fn keeps_raw(vt: &VType) -> bool {
    let time = vt.absolute_time || vt.relative_time;
    vt.calibrator.is_some()
        || (time && matches!(vt.enc, Encoding::Int(_) | Encoding::Float(_)))
        || match &vt.enc {
            Encoding::Aggregate(e) => {
                e.members.iter().any(|m| keeps_raw(&m.vtype))
            }
            Encoding::Array(e) => keeps_raw(&e.elem),
            Encoding::Int(_) => vt.kind == "float",
            _ => false,
        }
}

/// Gives a value's raw value, where decoding keeps none apart from it
/// (see [`keeps_raw`]): the integer an integer encoding holds, 0 or 1
/// for a boolean (or, kept under `--resolve-open unlisted-enum:accept`,
/// the other integer it held) and the value for an enumeration; the
/// `oneStringValue` or `zeroStringValue` a boolean held as text holds;
/// and any other value as it is, a time as its seconds.
///
/// # Arguments
///
/// * `v`  - The value, a single one.
/// * `vt` - Its type.
///
/// # Returns
///
/// The raw value.
pub(crate) fn raw_view<'v>(
    v: &'v Val,
    vt: &'v VType,
) -> crate::dynxtce::api::Datum<'v> {
    use crate::dynxtce::api::Datum;
    match (v, &vt.enc) {
        (Val::Bool(true), Encoding::String(_)) => Datum::Str(&vt.one_string),
        (Val::Bool(false), Encoding::String(_)) => Datum::Str(&vt.zero_string),
        (Val::Bool(b), _) => Datum::Int(*b as i128),
        (Val::Enum(i), _) => Datum::Int(*i as i128),
        _ => crate::dynxtce::api::to_datum(v),
    }
}

/// Gives the raw type of a type: the type its raw value has, with no
/// calibrator and no valid ranges, and the kind of its encoding: an
/// integer for an integer encoding and a float for a float encoding.
///
/// # Arguments
///
/// * `vt` - The type.
///
/// # Returns
///
/// The raw type.
pub fn raw_type(vt: &VType) -> VType {
    if let Encoding::Xform(_) = vt.enc {
        // The bytes on the wire, which decoding keeps as it reads them.
        return vt.raw_type().expect("data a transform decodes");
    }
    let mut r = vt.clone();
    r.calibrator = None;
    r.valid.clear();
    // A number held as text keeps its own size, which its text has none
    // of.
    if !matches!(r.enc, Encoding::String(_)) {
        r.eng = None;
    }
    match &mut r.enc {
        Encoding::Int(_) => r.kind = "int".into(),
        Encoding::Float(_) => r.kind = "float".into(),
        // A boolean held as text: the text, one of its two strings.
        Encoding::String(_) if r.kind == "bool" => r.kind = "string".into(),
        Encoding::Aggregate(e) => {
            for m in &mut e.members {
                m.vtype = Arc::new(raw_type(&m.vtype));
            }
        }
        Encoding::Array(e) => e.elem = Arc::new(raw_type(&e.elem)),
        _ => {}
    }
    r
}

/// Writes one value without checking it against its type's valid ranges,
/// as encoding does for a size it computes from what it sizes.
///
/// # Arguments
///
/// * `w`     - The writer.
/// * `vt`    - Its type.
/// * `v`     - The value.
/// * `vals`  - The values of the packet, which sizes come from.
/// * `inner` - The members of the aggregate the value is in, which a member's
///             size may come from.
///
/// # Errors
///
/// As [`write_val`]'s.
fn write_unchecked(
    w: &mut BitWriter<'_>,
    vt: &VType,
    v: &Val,
    vals: &dyn Look,
    inner: Inner<'_>,
) -> pk::Result<()> {
    if lsb_bytes(vt) {
        w.set_lsb(true);
        let r = write_plain(w, vt, v, vals, inner);
        w.set_lsb(false);
        return r;
    }
    write_plain(w, vt, v, vals, inner)
}

/// Gives the bits an integer encoding of 64 bits or fewer holds for a
/// value, before any BCD encoding: the value, through its calibrator if
/// it has one, as the encoding holds it.
///
/// # Arguments
///
/// * `vt`   - The value's type.
/// * `e`    - Its encoding.
/// * `v`    - The value.
/// * `vals` - The values of the packet so far, which calibrators read.
///
/// # Returns
///
/// The bits.
///
/// # Errors
///
/// OutOfRange, if the encoding can't hold it or it isn't of its type;
/// NotInvertible, if its calibrator can't be inverted.
fn int_bits(
    vt: &VType,
    e: &crate::model::IntEnc,
    v: &Val,
    vals: &dyn Look,
) -> pk::Result<u64> {
    let bits = e.bits as u32;
    let enc = int_enc(vt);
    Ok(match (vt.kind.as_str(), v) {
        ("int", Val::Int(x)) if vt.calibrator.is_some() => {
            let y = uncalibrate(vt, *x as f64, vals)?;
            pk::f64_to_int(y, bits, enc, F, round_mode(vt, vals))?
        }
        // A calibrated integer of more than 64 bits
        // (wide-calibration:double), through a double.
        ("int", Val::Big(x)) if vt.calibrator.is_some() => {
            let y = uncalibrate(vt, crate::dynxtce::wide::to_f64(x), vals)?;
            pk::f64_to_int(y, bits, enc, F, round_mode(vt, vals))?
        }
        ("int", Val::Int(x)) if vt.signed() => {
            pk::from_signed(*x as i64, bits, enc, F)?
        }
        ("int", Val::Int(x)) => pk::from_unsigned(*x as u64, bits, F)?,
        ("enum", Val::Enum(x)) => pk::from_signed(*x, bits, enc, F)?,
        ("bool", Val::Bool(b)) => *b as u64,
        // A raw value kept under unlisted-enum:accept (undefined 13).
        ("bool", Val::Int(x)) if vt.bool_raw => {
            let x = u64::try_from(*x)
                .map_err(|_| PacketError::OutOfRange { field: F })?;
            pk::from_unsigned(x, bits, F)?
        }
        (_, Val::Float(x)) => {
            let y = uncalibrate(vt, *x, vals)?;
            pk::f64_to_int(y, bits, enc, F, round_mode(vt, vals))?
        }
        _ => return Err(PacketError::OutOfRange { field: F }),
    })
}

/// Gives the raw value a float encoding holds for a value: a float's,
/// or a calibrated integer's (undefined 65), taken back through its type's
/// calibrator, if it has one.
///
/// # Arguments
///
/// * `vt`   - The value's type.
/// * `e`    - Its encoding.
/// * `v`    - The value.
/// * `vals` - The values of the packet so far, which calibrators read.
///
/// # Returns
///
/// The raw value.
///
/// # Errors
///
/// OutOfRange, if the value isn't of its type, or the encoding can't hold
/// the raw value; NotInvertible, if its calibrator can't be inverted.
fn float_raw(
    vt: &VType,
    e: &crate::model::FloatEnc,
    v: &Val,
    vals: &dyn Look,
) -> pk::Result<f64> {
    let x = match v {
        Val::Float(x) => *x,
        Val::Int(x) if vt.kind == "int" => *x as f64,
        // A calibrated integer of more than 64 bits
        // (wide-calibration:double), through a double.
        Val::Big(x) if vt.kind == "int" => crate::dynxtce::wide::to_f64(x),
        _ => return Err(PacketError::OutOfRange { field: F }),
    };
    let y = uncalibrate(vt, x, vals)?;
    fit(e, y, vals.rules())?;
    Ok(y)
}

/// Gives the bits a float encoding holds for a raw value.
///
/// # Arguments
///
/// * `e` - The encoding.
/// * `y` - The raw value.
///
/// # Returns
///
/// The bits.
///
/// # Errors
///
/// The runtime's, if the encoding's format can't hold it.
fn float_bits(e: &crate::model::FloatEnc, y: f64) -> pk::Result<u128> {
    if e.fmt == "IEEE754" && (e.bits == 32 || e.bits == 64) {
        return Ok(pk::float_to_raw(y, e.bits as u32) as u128);
    }
    let r = pk::float_encode(float_format(&e.fmt), e.bits as u32, y, F)?;
    Ok(if e.bits > 64 { r } else { r as u64 as u128 })
}

/// Refuses a finite raw value that an IEEE 754 encoding would hold as an
/// infinity, unless `--resolve-open float-overflow:ieee-overflow` lets it
/// round so (undefined 98).
///
/// # Arguments
///
/// * `e`     - The encoding.
/// * `y`     - The raw value.
/// * `rules` - The rules, which say whether it is refused.
///
/// # Errors
///
/// OutOfRange, if it is refused.
fn fit(e: &crate::model::FloatEnc, y: f64, rules: Rules) -> pk::Result<()> {
    if e.fmt == "IEEE754" && !rules.ieee_overflow {
        pk::float_fit(y, e.bits as u32, F)?;
    }
    Ok(())
}

/// Gives the value a float encoding holds for a raw value: the raw value
/// rounded to the encoding's precision.
///
/// # Arguments
///
/// * `e` - The encoding.
/// * `y` - The raw value.
///
/// # Returns
///
/// The value held, or None if the encoding's format can't hold it.
pub(crate) fn float_held(e: &crate::model::FloatEnc, y: f64) -> Option<f64> {
    float_bits(e, y).and_then(|b| float_value(e, b)).ok()
}

/// No values at all, as a calibrator is evaluated on a value alone, with
/// the rules of the mission's readings.
struct Bare {
    /// The rules.
    rules: Rules,
    /// No functions: none is evaluated.
    hooks: HookTable,
}

impl Look for Bare {
    fn val(&self, _id: i64) -> Option<&Val> {
        None
    }

    fn raw(&self, _id: i64) -> Option<&Val> {
        None
    }

    fn hooks(&self) -> &HookTable {
        &self.hooks
    }

    fn rules(&self) -> Rules {
        self.rules
    }
}

/// Gives the engineering value a packet holds for a value of a calibrated
/// float or integer type: the value taken back through the type's
/// calibrator to its raw value, the raw value rounded to what the type's
/// encoding holds, as encoding rounds it, and the result calibrated
/// again, as decoding calibrates it, and, for an integer type, rounded to
/// an integer its type holds, as decoding rounds it (the user, 2026-12-26
/// and 2026-12-28). The calibrator
/// is inverted as `--resolve-open calibrator-inverse:invert` inverts it
/// (undefined 158), whatever that point's reading: the caller decides
/// whether the reading lets it be.
///
/// # Arguments
///
/// * `vt`    - The type, a float or integer type with a calibrator, and
///             a float or integer encoding.
/// * `y`     - The engineering value.
/// * `rules` - The rules of the mission's readings: how a raw value is
///             rounded to an integer, and how a polynomial is computed.
///
/// # Returns
///
/// The engineering value held, or `None` if the type's encoding can't
/// hold the raw value.
///
/// # Errors
///
/// NotInvertible, if the calibrator can't be inverted: a polynomial of a
/// degree other than 1, a spline whose calibrated values don't steadily
/// rise or fall, or a math operation; the runtime's, if a spline doesn't
/// cover the value or the raw value; Missing, if a calibrator reads a
/// value of the packet; OutOfRange, if an integer type's calibrated value,
/// rounded, is outside what the type holds.
pub(crate) fn calibrated_held(
    vt: &VType,
    y: f64,
    rules: Rules,
) -> pk::Result<Option<f64>> {
    let vals = Bare {
        rules,
        hooks: HookTable::default(),
    };
    let x = invert(vt.calibrator.as_ref(), y, &vals, false)?;
    let held = match &vt.enc {
        Encoding::Float(e) => float_held(e, x),
        Encoding::Int(_) => int_held(vt, x, round_mode(vt, &vals)),
        _ => Some(x),
    };
    let Some(h) = held else {
        return Ok(None);
    };
    let y = apply(vt.calibrator.as_ref(), h, &vals)?;
    if vt.kind != "int" {
        return Ok(Some(y));
    }
    let (lo, lim) = rounding_bounds(vt);
    pk::round_to_int(y, lo, lim, F, round_mode(vt, &vals)).map(Some)
}

/// Gives the value a packet holds for a float in an integer encoding,
/// as its raw value: the float rounded to an integer as encoding rounds
/// it, as decoding gives that integer back.
///
/// # Arguments
///
/// * `vt`   - The type, whose encoding is an IntegerDataEncoding.
/// * `y`    - The value.
/// * `mode` - The rounding, as `--resolve-open calibrated-rounding`
///            gives it.
///
/// # Returns
///
/// The value held, or None if the encoding can't hold it, or the type's
/// encoding isn't an integer one.
pub(crate) fn int_held(vt: &VType, y: f64, mode: pk::Rounding) -> Option<f64> {
    let Encoding::Int(e) = &vt.enc else {
        return None;
    };
    if e.bits > 64 {
        // As wide as an f64 is precise, and wider: the rounded value.
        let r = pk::rounded(y, mode);
        return (r.is_finite() && (e.signed() || r >= 0.0)).then_some(r);
    }
    let bits = e.bits as u32;
    let enc = int_enc(vt);
    let raw = pk::f64_to_int(y, bits, enc, F, mode).ok()?;
    if let Some(packed) = bcd(&e.encoding) {
        pk::bcd_encode(raw, bits, packed, F).ok()?;
    }
    Some(pk::int_to_f64(raw, bits, enc))
}

/// Gives the raw value a float encoding's bits hold.
///
/// # Arguments
///
/// * `e`   - The encoding.
/// * `raw` - The bits.
///
/// # Returns
///
/// The raw value.
///
/// # Errors
///
/// The runtime's, if the bits aren't a value of the encoding's format.
fn float_value(e: &crate::model::FloatEnc, raw: u128) -> pk::Result<f64> {
    if e.fmt == "IEEE754" && (e.bits == 32 || e.bits == 64) {
        return Ok(pk::float_from_raw(raw as u64, e.bits as u32));
    }
    pk::float_decode(float_format(&e.fmt), e.bits as u32, raw, F)
}

/// Puts the raw values that encoding an aggregate or array writes, or a
/// value of one, in the room kept for them: what [`kept_raw`] gives for
/// each integer or float encoding inside it, and the value itself for
/// any other.
///
/// # Arguments
///
/// * `vt`   - The value's type.
/// * `v`    - The value.
/// * `dst`  - The room, which [`Values::room_for_raws`] made.
/// * `vals` - The values of the packet so far, which calibrators read.
///
/// # Errors
///
/// As writing the value fails.
fn raw_into(
    vt: &VType,
    v: &Val,
    dst: &mut Val,
    vals: &dyn Look,
) -> pk::Result<()> {
    match (&vt.enc, v, &mut *dst) {
        (Encoding::Aggregate(e), Val::Agg(ms), Val::Agg(ds))
            if ds.len() == ms.len() =>
        {
            for ((m, x), d) in e.members.iter().zip(ms).zip(ds.iter_mut()) {
                raw_into(&m.vtype, x, d, vals)?;
            }
            Ok(())
        }
        (Encoding::Array(e), Val::Arr(es, n), Val::Arr(ds, dn)) => {
            for (i, x) in es[..*n].iter().enumerate() {
                if i == ds.len() {
                    ds.push(Val::Int(0));
                }
                raw_into(&e.elem, x, &mut ds[i], vals)?;
            }
            *dn = *n;
            Ok(())
        }
        (Encoding::Int(_) | Encoding::Float(_), _, _) => {
            match kept_raw(vt, v, vals)? {
                KeptRaw::Val(x) => assign(dst, &x),
                KeptRaw::Wide(x) => match dst {
                    Val::Big(d) => **d = x,
                    d => *d = Val::Big(Box::new(x)),
                },
            }
            Ok(())
        }
        _ => {
            assign(dst, v);
            Ok(())
        }
    }
}

/// A raw value that encoding a value writes, as [`kept_raw`] gives it.
// Its wide variant is held unboxed on purpose: a raw value is kept while a
// packet is encoded, and boxing it would allocate then, which the codec
// does only where dynamic allocation was asked for.
#[allow(clippy::large_enum_variant)]
enum KeptRaw {
    /// An integer of 64 bits or fewer, or a float.
    Val(Val),
    /// An integer of more than 64 bits.
    Wide(crate::dynxtce::wide::WideInt),
}

/// Gives the raw value that encoding a value writes, which a comparison
/// with `useCalibratedValue` false reads: what its integer or float
/// encoding holds, before any calibrator.
///
/// # Arguments
///
/// * `vt`   - The value's type, with an integer or a float encoding.
/// * `v`    - The value, or the raw value the application gave.
/// * `vals` - The values of the packet so far, which calibrators read.
///
/// # Returns
///
/// The raw value: an integer or a float, or one of more than 64 bits
/// unboxed, so that keeping it doesn't allocate.
///
/// # Errors
///
/// As writing the value fails.
fn kept_raw(vt: &VType, v: &Val, vals: &dyn Look) -> pk::Result<KeptRaw> {
    let wide = |e: &crate::model::IntEnc, y: f64| {
        let mut ob = [0u8; crate::dynxtce::wide::MAX_BYTES];
        let signed = int_enc(vt) != IntEncoding::Unsigned;
        let w = wide_form(vt, e, &mut ob, signed);
        let x = crate::dynxtce::wide::raw_of_f64(w, y, round_mode(vt, vals))?;
        Ok(KeptRaw::Wide(x))
    };
    match (&vt.enc, v) {
        // A raw integer of more than 64 bits is kept unboxed, as the room
        // made for it holds it.
        (Encoding::Int(e), Val::RawInt(x)) if e.bits > 64 => {
            Ok(KeptRaw::Wide(crate::dynxtce::wide::from_i128(*x)))
        }
        (Encoding::Int(e), Val::RawBig(x)) if e.bits > 64 => {
            Ok(KeptRaw::Wide(**x))
        }
        (Encoding::Int(e), Val::RawU128(x)) if e.bits > 64 => {
            Ok(KeptRaw::Wide(crate::dynxtce::wide::from_u128(*x)))
        }
        (_, Val::RawInt(x)) => Ok(KeptRaw::Val(Val::Int(*x))),
        (_, Val::RawBig(x)) => Ok(KeptRaw::Val(Val::Int(
            crate::dynxtce::wide::to_i128(x)
                .ok_or(PacketError::OutOfRange { field: F })?,
        ))),
        (_, Val::RawU128(x)) => Ok(KeptRaw::Val(Val::Int(
            i128::try_from(*x)
                .map_err(|_| PacketError::OutOfRange { field: F })?,
        ))),
        (_, Val::RawFloat(x)) => Ok(KeptRaw::Val(Val::Float(*x))),
        (Encoding::Int(e), Val::Big(x))
            if e.bits > 64 && vt.calibrator.is_some() =>
        {
            wide(e, uncalibrate(vt, crate::dynxtce::wide::to_f64(x), vals)?)
        }
        (Encoding::Int(e), Val::Big(x)) if e.bits > 64 => {
            Ok(KeptRaw::Wide(**x))
        }
        (Encoding::Int(e), Val::Bool(b)) if e.bits > 64 => {
            Ok(KeptRaw::Val(Val::Int(*b as i128)))
        }
        // A raw value kept under unlisted-enum:accept (undefined 13).
        (Encoding::Int(e), Val::Int(x)) if e.bits > 64 && vt.bool_raw => {
            Ok(KeptRaw::Val(Val::Int(*x)))
        }
        (Encoding::Int(e), Val::Float(x)) if e.bits > 64 => {
            wide(e, uncalibrate(vt, *x, vals)?)
        }
        (Encoding::Int(e), Val::Int(x)) if e.bits > 64 => {
            wide(e, uncalibrate(vt, *x as f64, vals)?)
        }
        (Encoding::Int(e), _) => {
            let b = int_bits(vt, e, v, vals)?;
            let x = pk::to_signed(b, e.bits as u32, int_enc(vt));
            Ok(KeptRaw::Val(Val::Int(
                if int_enc(vt) == IntEncoding::Unsigned {
                    b as i128
                } else {
                    x as i128
                },
            )))
        }
        (Encoding::Float(e), _) => {
            let raw = float_bits(e, float_raw(vt, e, v, vals)?)?;
            Ok(KeptRaw::Val(Val::Float(float_value(e, raw)?)))
        }
        _ => Err(PacketError::OutOfRange { field: F }),
    }
}

/// Gives the raw value of a float held in an integer encoding without a
/// calibrator, and not a time: the integer the encoding holds for it,
/// rounded as encoding rounds it. XTCE makes the raw value of such an
/// encoding the integer it holds, a "raw count" (660.1-G-2
/// 4.3.2.4.6.5), and so a value [`crate::dynxtce::Store::set`] gives a
/// float has that integer as its raw value. It needs nothing but the
/// value: a calibrator, which may read other values, would need them.
///
/// # Arguments
///
/// * `vt`    - The value's type.
/// * `x`     - The value.
/// * `rules` - How values are rounded, as the mission's `--resolve-open`
///             says.
///
/// # Returns
///
/// The raw value, an integer, or `None` for a value of any other type.
///
/// # Errors
///
/// OutOfRange, if the encoding can't hold the value rounded.
pub(crate) fn float_count(
    vt: &VType,
    x: f64,
    rules: Rules,
) -> Option<pk::Result<crate::dynxtce::api::Datum<'static>>> {
    use crate::dynxtce::api::Datum;
    let Encoding::Int(e) = &vt.enc else {
        return None;
    };
    let time = vt.absolute_time || vt.relative_time;
    if vt.kind != "float" || vt.calibrator.is_some() || time {
        return None;
    }
    let (bits, enc) = (e.bits as u32, int_enc(vt));
    let mode = crate::resolve::rounding(rules.round_all, false);
    Some(pk::f64_to_wide(x, bits, enc, F, mode).map(|raw| {
        if enc == IntEncoding::Unsigned {
            match i128::try_from(raw) {
                Ok(i) => Datum::Int(i),
                Err(_) => Datum::UInt(raw),
            }
        } else {
            Datum::Int(pk::wide_to_signed(raw, bits, enc))
        }
    }))
}

/// Says whether a raw value a program gave is the one encoding a value
/// writes, as packing a value a node fixes, set raw, compares them: an
/// integer or float encoding's raw value is compared with the value's,
/// after its calibrator is inverted and it is rounded as encoding rounds
/// it; any other value, which has no calibrator, is compared as it is.
/// It doesn't allocate.
///
/// # Arguments
///
/// * `vt`   - The value's type.
/// * `want` - The value, an engineering value.
/// * `got`  - The raw value given.
/// * `vals` - The values of the packet so far, which calibrators read.
///
/// # Returns
///
/// Whether they are the same; false if the value can't be encoded.
pub(crate) fn raw_is(
    vt: &VType,
    want: &Val,
    got: &Val,
    vals: &dyn Look,
) -> bool {
    use crate::dynxtce::wide;
    let k = match &vt.enc {
        Encoding::Int(_) | Encoding::Float(_) => kept_raw(vt, want, vals),
        // A boolean held as text is compared as its text.
        _ => return raw_view(want, vt) == raw_view(got, vt),
    };
    let int = |i: i128| match got {
        Val::Int(g) | Val::RawInt(g) => *g == i,
        Val::Big(b) | Val::RawBig(b) => wide::to_i128(b) == Some(i),
        Val::RawU128(u) => i128::try_from(*u) == Ok(i),
        _ => false,
    };
    match k {
        Ok(KeptRaw::Val(Val::Int(i))) => int(i),
        Ok(KeptRaw::Val(Val::Float(x))) => {
            matches!(got, Val::Float(g) | Val::RawFloat(g) if *g == x)
        }
        Ok(KeptRaw::Wide(w)) => match wide::to_i128(&w) {
            Some(i) => int(i),
            None => match got {
                Val::Big(b) | Val::RawBig(b) => **b == w,
                Val::RawU128(u) => wide::to_u128(&w) == Some(*u),
                _ => false,
            },
        },
        _ => false,
    }
}

/// Gives the engineering value of a raw value a program gave, which
/// packing writes as it is, as decoding the same bits would give it:
/// calibrated, rounded as decoding rounds it, and an enumeration's,
/// boolean's or integer's as such. Everything that reads a value while
/// packing, such as a criterion, an IncludeCondition, a size or an
/// algorithm's input, reads the engineering value, not the raw one.
///
/// # Arguments
///
/// * `vt`   - The value's type.
/// * `x`    - The value as packing holds it.
/// * `vals` - The values of the packet, which a calibrator reads.
///
/// # Returns
///
/// The engineering value; `None` if `x` isn't a raw value given, or is
/// an integer of more than 128 bits with no calibrator, whose raw value
/// is its engineering value already and is read as it is.
///
/// # Errors
///
/// As calibrating or rounding the value fails.
pub(crate) fn eng_of_raw(
    vt: &VType,
    x: &Val,
    vals: &dyn Look,
) -> pk::Result<Option<Val>> {
    use crate::dynxtce::wide;
    let (int, f) = match x {
        Val::RawInt(i) => (Some(*i), *i as f64),
        Val::RawU128(u) => (i128::try_from(*u).ok(), *u as f64),
        Val::RawBig(b) => (wide::to_i128(b), wide::to_f64(b)),
        Val::RawFloat(y) => {
            return Ok(Some(Val::Float(calibrate(vt, *y, vals)?)))
        }
        // A boolean held as text, given as its text: as decoding reads
        // it, one of its two strings, and refused if neither.
        Val::Str(s) if vt.kind == "bool" => {
            return if *s == vt.one_string {
                Ok(Some(Val::Bool(true)))
            } else if *s == vt.zero_string {
                Ok(Some(Val::Bool(false)))
            } else {
                Err(PacketError::OutOfRange { field: F })
            };
        }
        _ => return Ok(None),
    };
    Ok(Some(match vt.kind.as_str() {
        "int" if vt.calibrator.is_some() => {
            let y = calibrate(vt, f, vals)?;
            if !vt.wide() {
                Val::Int(round_int(vt, y, vals)?)
            } else {
                // Rounded as put_rounded rounds it, without the room for
                // a wide integer, which only the value's storage has.
                let w = vt.width() as i32;
                let (lo, lim) = if vt.signed() {
                    (-(2f64.powi(w - 1)), 2f64.powi(w - 1))
                } else {
                    (0.0, 2f64.powi(w))
                };
                let v = pk::round_to_int(y, lo, lim, F, round_mode(vt, vals))?;
                match vt.signed() {
                    true => Val::Int(v as i128),
                    false => match i128::try_from(v as u128) {
                        Ok(i) => Val::Int(i),
                        // 2^127 or more: compared as a float.
                        Err(_) => Val::Float(y),
                    },
                }
            }
        }
        "int" => match int {
            Some(i) => Val::Int(i),
            None => return Ok(None),
        },
        "enum" => match int.and_then(|i| i64::try_from(i).ok()) {
            Some(i) => Val::Enum(i),
            None => return Err(PacketError::OutOfRange { field: F }),
        },
        "bool" => Val::Bool(f != 0.0),
        _ => Val::Float(calibrate(vt, f, vals)?),
    }))
}

/// Gives what a value reads as while packing: its engineering value, as
/// [`eng_of_raw`] gives it, for a raw value a program gave; the value
/// itself otherwise.
///
/// # Arguments
///
/// * `x`    - The value as packing holds it.
/// * `vt`   - Its type.
/// * `vals` - The values of the packet, which a calibrator reads.
///
/// # Returns
///
/// The value read.
///
/// # Errors
///
/// As [`eng_of_raw`]'s.
pub(crate) fn eng_view<'v>(
    x: &'v Val,
    vt: &VType,
    vals: &dyn Look,
) -> pk::Result<std::borrow::Cow<'v, Val>> {
    Ok(match eng_of_raw(vt, x, vals)? {
        Some(v) => std::borrow::Cow::Owned(v),
        None => std::borrow::Cow::Borrowed(x),
    })
}

/// Writes one value, in the writer's usual bit order.
///
/// # Arguments
///
/// * `w`     - The writer.
/// * `vt`    - Its type.
/// * `v`     - The value.
/// * `vals`  - The values of the packet so far, which sizes come from.
/// * `inner` - The members of the aggregate the value is in, which a member's
///             size may come from.
///
/// # Errors
///
/// As [`write_val`]'s.
fn write_plain(
    w: &mut BitWriter<'_>,
    vt: &VType,
    v: &Val,
    vals: &dyn Look,
    inner: Inner<'_>,
) -> pk::Result<()> {
    let bad = PacketError::BadSize { field: F };
    match (&vt.enc, v) {
        (Encoding::Aggregate(e), Val::Agg(ms)) => {
            copy_checks(e, v, vals)?;
            let me = Inner {
                members: &e.members,
                vals: ms,
                outer: Some(&inner),
            };
            for (m, x) in e.members.iter().zip(ms) {
                match (x, &m.fill) {
                    (Val::Maybe(x, true), Some(_)) => {
                        write_val(w, &m.vtype, x, vals, me)?
                    }
                    // Left out, so filled in from its array's length.
                    (Val::Maybe(_, false), Some(fl)) => {
                        let x = Val::Int(filled(fl, me)? as i128);
                        write_val(w, &m.vtype, &x, vals, me)?
                    }
                    _ => write_val(w, &m.vtype, x, vals, me)?,
                }
            }
            Ok(())
        }
        (Encoding::Xform(e), _) => {
            // The bytes it must make, which another value may give.
            let cap = e.raw as usize;
            let raw = match &e.dyn_ {
                Some(d) => Some(size_of(d, vals, inner)?),
                // Whatever the encoding algorithm makes, up to `cap`.
                None if e.rest => None,
                None => Some(cap),
            };
            match v {
                Val::Float(x) if e.time => {
                    let t = if (e.scale, e.offset) == (1.0, 0.0) {
                        *x
                    } else {
                        (*x - e.offset) / e.scale
                    };
                    call_hook(
                        &e.encode,
                        &e.encode_inputs,
                        vals,
                        w,
                        pick!(TimeToIn),
                        |w, g, i| {
                            let f = |s: f64, o: &mut [u8]| g(i, s, o);
                            w.time_to_with(Some(f), t, raw, cap, F)
                        },
                        |w| {
                            let f = time_to(&e.encode, vals)?;
                            Ok(w.time_to(f.f, t, raw, cap, F))
                        },
                    )?
                }
                Val::Bytes(b) if !e.time => call_hook(
                    &e.encode,
                    &e.encode_inputs,
                    vals,
                    w,
                    pick!(BinaryToIn),
                    |w, g, i| {
                        let f = |d: &[u8], o: &mut [u8]| g(i, d, o);
                        w.binary_to_with(Some(f), b, raw, cap, F)
                    },
                    |w| {
                        let f = binary_to(&e.encode, vals)?;
                        Ok(w.binary_to(f.f, b, raw, cap, F))
                    },
                )?,
                _ => Err(PacketError::OutOfRange { field: F }),
            }
        }
        (Encoding::Array(e), Val::Arr(all, used)) => {
            let es = &all[..*used];
            let n = count_of(&e.count, vals, inner)?;
            if es.len() != given_len(e, n) {
                return Err(bad);
            }
            for (i, x) in es.iter().cycle().take(n as usize).enumerate() {
                if i > 0 && !matches!(e.gap, Count::Int(0)) {
                    w.skip(count_of(&e.gap, vals, inner)?, F)?;
                }
                write_val(w, &e.elem, x, vals, inner)?;
            }
            Ok(())
        }
        (Encoding::Int(e), _) if e.bits > 64 => {
            let mut ob = [0u8; crate::dynxtce::wide::MAX_BYTES];
            let w_ = wide_form(vt, e, &mut ob, vt.signed());
            match v {
                Val::Float(x) => {
                    let y = uncalibrate(vt, *x, vals)?;
                    crate::dynxtce::wide::write_f64(
                        w,
                        w_,
                        y,
                        round_mode(vt, vals),
                    )
                }
                Val::Int(x) if vt.calibrator.is_some() => {
                    let y = uncalibrate(vt, *x as f64, vals)?;
                    crate::dynxtce::wide::write_f64(
                        w,
                        w_,
                        y,
                        round_mode(vt, vals),
                    )
                }
                Val::Big(x) if vt.calibrator.is_some() => {
                    let x = crate::dynxtce::wide::to_f64(x);
                    let y = uncalibrate(vt, x, vals)?;
                    crate::dynxtce::wide::write_f64(
                        w,
                        w_,
                        y,
                        round_mode(vt, vals),
                    )
                }
                Val::Bool(b) => write_wide_plain(w, w_, *b as i128),
                // A raw value kept under unlisted-enum:accept (undefined
                // 13).
                Val::Int(x) if vt.bool_raw => write_wide_plain(w, w_, *x),
                Val::Big(x) => crate::dynxtce::wide::write(w, w_, x),
                _ => Err(PacketError::OutOfRange { field: F }),
            }
        }
        (Encoding::Int(e), _) => {
            let bits = e.bits as u32;
            let mut raw = int_bits(vt, e, v, vals)?;
            if let Some(packed) = bcd(&e.encoding) {
                raw = pk::bcd_encode(raw, bits, packed, F)?;
            }
            raw_write(w, e.bits, &e.order, e.lsb, raw as u128)?;
            Ok(())
        }
        (Encoding::Float(e), _) => {
            let raw = float_bits(e, float_raw(vt, e, v, vals)?)?;
            raw_write(w, e.bits, &e.order, e.lsb, raw)?;
            Ok(())
        }
        (Encoding::Binary(e), Val::Bytes(_) | Val::Str(_)) => {
            let data = match v {
                Val::Bytes(b) => &b[..],
                Val::Str(s) => s.as_bytes(),
                _ => unreachable!("bytes or a string"),
            };
            match &e.dyn_ {
                Some(d) if e.dyn_bits => {
                    // A size in bits, held right-aligned in the bytes that
                    // hold its bits, and laid out as binary-span says
                    // where it isn't whole bytes (incomplete 6).
                    let n = bits_of(d, vals, inner)?;
                    if data.len() != n.div_ceil(8) {
                        return Err(bad);
                    }
                    pk::write_binary_bits(w, data, n, F)?;
                    w.binary_span(n, e.dyn_span as u8, F)
                }
                Some(d) => {
                    if data.len() != size_of(d, vals, inner)? {
                        return Err(bad);
                    }
                    w.bytes(data)
                }
                None if e.rest => {
                    pk::write_rest(w, data, (e.bits / 8) as usize, F)
                }
                None => {
                    pk::write_binary_bits(w, data, e.bits as usize, F)?;
                    // The rest of its last byte, under
                    // binary-span:whole-bytes (incomplete 6): zeros.
                    w.zeros(e.pad.max(0) as usize)
                }
            }
        }
        (Encoding::String(e), Val::Int(_) | Val::Float(_)) => {
            // A number held as text (number-text:decimal-text).
            let sp = match &e.dyn_ {
                Some(d) => spec(e).sized(size_of(d, vals, inner)?),
                None => spec(e),
            };
            let mut b = [0u8; pk::NUMBER_TEXT_MAX];
            let text = match v {
                Val::Int(x) => {
                    let bits = vt.width_bits() as u32;
                    pk::int_to_text(*x, bits, vt.signed(), F, &mut b)?
                }
                Val::Float(x) => pk::float_to_text(*x, &mut b),
                _ => unreachable!("a number"),
            };
            pk::write_string(w, &sp, text, F)
        }
        (Encoding::String(e), Val::Bool(_) | Val::Str(_)) => {
            let sp = match &e.dyn_ {
                Some(d) => spec(e).sized(size_of(d, vals, inner)?),
                None => spec(e),
            };
            let s = match v {
                Val::Bool(true) => &vt.one_string,
                Val::Bool(false) => &vt.zero_string,
                Val::Str(s) => s,
                _ => unreachable!("a string or boolean"),
            };
            pk::write_string(w, &sp, s, F)
        }
        _ => Err(PacketError::OutOfRange { field: F }),
    }
}

/// The position of a computed field that encoding hasn't written, as
/// one in an include condition that doesn't hold.
const ABSENT: usize = usize::MAX;

/// The state of an encoding.
struct Enc<'w, 'b> {
    /// The writer.
    w: &'w mut BitWriter<'b>,
    /// The storage, holding the packet's values.
    ws: &'w mut Workspace,
    /// The plan, which numbers the names errors are about.
    plan: &'w Plan,
    /// Whether the program gave the list of copies of a repeated container
    /// being written, so that the values of its entries are ones it gave.
    copy_given: bool,
    /// The packet being written.
    node: &'w Node,
}

impl Enc<'_, '_> {
    /// Says whether the program gave a value that encoding takes from it:
    /// one of the node's fields it set, or an entry of a copy of a list it
    /// set, and not a checksum field or a value the packet works out.
    ///
    /// # Arguments
    ///
    /// * `l` - The value.
    ///
    /// # Returns
    ///
    /// Whether it did.
    fn given(&self, l: &Local) -> bool {
        let i = l.id as usize;
        !l.computed()
            && !self.ws.derived[i]
            && (self.ws.given[i]
                || (self.copy_given && self.ws.vals.val(l.id).is_some()))
    }

    /// Checks, under `--resolve-open excluded-value:runtime-error`, that
    /// the program gave no value for an entry whose include condition
    /// doesn't hold, which is left out of the packet with every entry
    /// inside it (undefined 97).
    ///
    /// A field that another entry of the packet writes isn't lost, and
    /// isn't refused.
    ///
    /// # Arguments
    ///
    /// * `item` - The entry: its condition, as an item.
    /// * `c`    - The entry's condition, which doesn't hold.
    ///
    /// # Errors
    ///
    /// Excluded, naming the first value given and the condition; as
    /// `cond_holds` for a criterion that can't be evaluated.
    fn excluded(&self, item: &Item, c: &Cond) -> CodecResult<()> {
        if c.group != 0 || !self.plan.check_excluded {
            return Ok(());
        }
        let recs = self.plan.recs();
        let mut found = None;
        let mut err = Ok(());
        // The entry itself, as an item, to look outside of.
        let me = std::slice::from_ref(item);
        each_value(
            &c.items,
            &mut |l| {
                let l = l.get(recs);
                if found.is_some() || err.is_err() || !self.given(l) {
                    return;
                }
                // A field another entry writes isn't lost.
                match self.written_by_other(l, me) {
                    Ok(true) => {}
                    Ok(false) => {
                        found = Some((
                            self.plan.name_id(&l.name),
                            self.plan.excluded_id(l, &c.criteria),
                        ))
                    }
                    Err(e) => err = Err(e),
                }
            },
            recs,
        );
        err?;
        match found {
            Some((field, detail)) => Err(CodecError {
                error: PacketError::Excluded {
                    field: F,
                    condition: F,
                },
                field,
                detail,
            }),
            None => Ok(()),
        }
    }

    /// Says whether two values are one field of the packet: the same
    /// value, or two entries of one parameter or argument, which the
    /// program sets in the same slots.
    ///
    /// # Arguments
    ///
    /// * `a` - One value.
    /// * `b` - The other.
    ///
    /// # Returns
    ///
    /// Whether they are.
    fn same_field(&self, a: &Local, b: &Local) -> bool {
        let slot = |l: &Local| self.ws.slot[l.id as usize];
        a.id == b.id || (slot(a) != usize::MAX && slot(a) == slot(b))
    }

    /// Counts the entries among some items, through the conditions and
    /// transforms among them, that are one field with a value.
    ///
    /// # Arguments
    ///
    /// * `items` - The items.
    /// * `l`     - The value.
    ///
    /// # Returns
    ///
    /// How many there are.
    fn count_field(&self, items: &[Item], l: &Local) -> usize {
        let recs = self.plan.recs();
        let mut n = 0;
        each_value(
            items,
            &mut |x| n += usize::from(self.same_field(x.get(recs), l)),
            recs,
        );
        n
    }

    /// Says whether an entry outside some items that is one field with a
    /// value is written: one of the packet, through its bases, whose
    /// include conditions hold, and, among alternatives, inside one that
    /// is taken.
    ///
    /// # Arguments
    ///
    /// * `l`    - The value.
    /// * `skip` - The items not to look in: the entry or group of
    ///            alternatives that leaves the value out.
    ///
    /// # Returns
    ///
    /// Whether one is.
    ///
    /// # Errors
    ///
    /// As `cond_holds` for a criterion that can't be evaluated.
    fn written_by_other(&self, l: &Local, skip: &[Item]) -> CodecResult<bool> {
        let recs = self.plan.recs();
        if self.written_in(&self.node.own_items, l, skip)? {
            return Ok(true);
        }
        let mut at = Some(self.node);
        while let Some(m) = at {
            if self.written_in(&m.items, l, skip)? {
                return Ok(true);
            }
            at = m.base.as_ref().map(|b| b.get(recs));
        }
        Ok(false)
    }

    /// Says whether an entry among some items, other than those skipped,
    /// that is one field with a value is written, as
    /// [`Enc::written_by_other`] does for the packet.
    ///
    /// # Arguments
    ///
    /// * `items` - The items.
    /// * `l`     - The value.
    /// * `skip`  - The items not to look in.
    ///
    /// # Returns
    ///
    /// Whether one is.
    ///
    /// # Errors
    ///
    /// As `cond_holds` for a criterion that can't be evaluated.
    fn written_in(
        &self,
        items: &[Item],
        l: &Local,
        skip: &[Item],
    ) -> CodecResult<bool> {
        let recs = self.plan.recs();
        let skipped = skip.as_ptr_range();
        // The group of alternatives tried in order one of which was taken.
        let mut first_taken = 0;
        for it in items {
            if skipped.contains(&(it as *const Item)) {
                continue;
            }
            let found = match it {
                Item::Value(v) => self.same_field(v.local.get(recs), l),
                Item::Cond(c) => {
                    if c.choice == Choice::First && c.group == first_taken {
                        continue;
                    }
                    let holds = cond_holds(c, &self.ws.vals)
                        .map_err(at(self.plan, &self.node.key))?;
                    if holds && c.choice == Choice::First {
                        first_taken = c.group;
                    }
                    holds && self.written_in(&c.items, l, skip)?
                }
                Item::Transform(t) => {
                    self.written_in(&t.get(recs).items, l, skip)?
                }
                _ => false,
            };
            if found {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Checks, under `--resolve-open excluded-value:runtime-error`, that
    /// the program gave no value that a group of alternatives leaves out
    /// of the packet: one for a parameter an IndirectParameterRefEntry
    /// didn't choose, or for an entry of a container derived from an
    /// included abstract one that wasn't chosen (undefined 97). A value
    /// that is one field with an entry of an alternative taken, or with
    /// an entry outside the group, is written there, and isn't refused.
    ///
    /// # Arguments
    ///
    /// * `arms` - The group's alternatives, in order.
    ///
    /// # Errors
    ///
    /// Excluded, naming the first value given that is left out and what
    /// was chosen instead; as `cond_holds` for a criterion that can't be
    /// evaluated.
    fn not_chosen(&self, arms: &[Item]) -> CodecResult<()> {
        if !self.plan.check_excluded {
            return Ok(());
        }
        let recs = self.plan.recs();
        /// Gives an item as an alternative.
        ///
        /// # Arguments
        ///
        /// * `it` - The item.
        ///
        /// # Returns
        ///
        /// The item's Cond, or `None` if it is no Cond.
        fn cond(it: &Item) -> Option<&Cond> {
            match it {
                Item::Cond(c) => Some(c),
                _ => None,
            }
        }
        let holds = |c: &Cond| {
            cond_holds(c, &self.ws.vals).map_err(at(self.plan, &self.node.key))
        };
        // The first taken: the only one, but where they are laid over one
        // another.
        let mut first = arms.len();
        for (k, c) in arms.iter().filter_map(cond).enumerate() {
            if holds(c)? {
                first = k;
                break;
            }
        }
        let taken = |c: &Cond, k: usize| -> CodecResult<bool> {
            Ok(match c.choice {
                Choice::Overlay => holds(c)?,
                _ => k == first,
            })
        };
        let mut found = None;
        for (j, c) in arms.iter().filter_map(cond).enumerate() {
            if taken(c, j)? {
                continue;
            }
            let mut err = Ok(());
            each_value(
                &c.items,
                &mut |l| {
                    let l = l.get(recs);
                    if found.is_some() || err.is_err() || !self.given(l) {
                        return;
                    }
                    // Written where an alternative taken holds it.
                    let mut written = false;
                    for (k, a) in arms.iter().filter_map(cond).enumerate() {
                        if !written && self.count_field(&a.items, l) > 0 {
                            match taken(a, k) {
                                Ok(t) => written = t,
                                Err(e) => err = Err(e),
                            }
                        }
                    }
                    // Or outside the group.
                    if !written {
                        match self.written_by_other(l, arms) {
                            Ok(true) => {}
                            Ok(false) => {
                                found = Some(self.plan.name_id(&l.name))
                            }
                            Err(e) => err = Err(e),
                        }
                    }
                },
                recs,
            );
            err?;
            if found.is_some() {
                break;
            }
        }
        let Some(field) = found else { return Ok(()) };
        let group = cond(&arms[0]).map_or(0, |c| c.group);
        Err(CodecError {
            error: PacketError::Excluded {
                field: F,
                condition: F,
            },
            field,
            detail: self.plan.group_id(group, first),
        })
    }

    /// Gives the position of a Mark.
    ///
    /// # Arguments
    ///
    /// * `m` - The Mark's number; 0 is the packet's start.
    ///
    /// # Returns
    ///
    /// The position.
    fn mark(&self, m: i64) -> usize {
        if m == 0 {
            0
        } else {
            self.ws.marks[m as usize]
        }
    }

    /// Keeps the raw value a value just written has, when a comparison
    /// reads it.
    ///
    /// # Arguments
    ///
    /// * `l`     - The value's Local.
    /// * `start` - Where it was written, in bits.
    ///
    /// # Errors
    ///
    /// As writing the value does.
    fn keep(&mut self, l: &Local, start: usize) -> CodecResult<()> {
        if l.raw.is_none() && l.raw_members.is_empty() {
            return Ok(());
        }
        if self.ws.vals.val(l.id).is_none() {
            return Ok(());
        }
        if let Encoding::Xform(_) = l.vt().enc {
            // The bytes on the wire, which the transform made.
            let (a, b) = (start / 8, self.w.position() / 8);
            self.ws.vals.keep_bytes(l.id, &self.w.buf[a..b]);
            return Ok(());
        }
        if !l.raw_members.is_empty() {
            // An aggregate's or array's raw values, in the room kept for
            // them.
            let mut k = self.ws.vals.take_kept(l.id);
            let x = self.ws.vals.val(l.id).expect("a value");
            let got = raw_into(l.vt(), x, &mut k, &self.ws.vals);
            self.ws.vals.put_kept(l.id, k);
            return got.map_err(at(self.plan, &l.name));
        }
        let x = self.ws.vals.val(l.id).expect("a value");
        let k = kept_raw(l.vt(), x, &self.ws.vals)
            .map_err(at(self.plan, &l.name))?;
        match k {
            KeptRaw::Val(v) => self.ws.vals.keep(l.id, &v),
            KeptRaw::Wide(x) => self.ws.vals.keep_wide(l.id, &x),
        }
        Ok(())
    }

    /// Puts the checksum of what a check covers into its field, unless it
    /// is computed elsewhere: before a transform when it has a `stop`,
    /// and otherwise once the packet is encoded; nothing if the field
    /// isn't there.
    ///
    /// # Arguments
    ///
    /// * `c`     - The check.
    /// * `early` - Whether this is before the transform of its field.
    ///
    /// # Errors
    ///
    /// The runtime's, if the bits it covers aren't all written.
    fn patch(&mut self, c: &Check, early: bool) -> CodecResult<()> {
        let l = c.local.get(self.plan.recs());
        // Under check-encode:caller-value the field holds what the
        // program gives (undefined 93).
        if c.late.is_some() || c.stop.is_some() != early || !l.computed() {
            return Ok(());
        }
        let Encoding::Int(e) = &l.vt().enc else {
            unreachable!("an integer")
        };
        if !c.parts.is_empty() {
            // Split into segments: each gets its bits of the value.
            let (start, end) =
                region(c, &self.ws.marks, 0, self.w.packet_end());
            let spec = checksum_spec(&c.spec, &self.ws.vals)
                .map_err(at(self.plan, &l.name))?
                .0;
            for p in &c.parts {
                self.w
                    .patch_checksum_part(
                        &spec,
                        start,
                        end,
                        self.ws.marks[p.mark as usize],
                        p.bits as u32,
                        p.shift as u32,
                        p.total as u32,
                        matches!(e.order, Order::Le),
                        F,
                    )
                    .map_err(at(self.plan, &l.name))?;
            }
            return Ok(());
        }
        let at_ = self.ws.computed[l.id as usize];
        if at_ == ABSENT {
            // Its field isn't there, and so nothing is computed.
            return Ok(());
        }
        let (start, end) = region(c, &self.ws.marks, at_, self.w.packet_end());
        let (bits, le) = (e.bits as u32, matches!(e.order, Order::Le));
        let (skip, skip_bits) = hole(c, at_, bits);
        let vals = &self.ws.vals;
        let w = &mut self.w;
        call_hook(
            &sum_hook(c),
            &c.inputs,
            vals,
            w,
            pick!(ChecksumIn),
            |w, g, i| {
                let f = |d: &[u8], s, e| g(i, d, s, e);
                w.patch_checksum_by(f, start, end, at_, bits, le, F, F)
            },
            |w| {
                Ok(checksum_spec(&c.spec, vals).and_then(|k| {
                    w.patch_checksum_skip(
                        &k.0, start, end, skip, skip_bits, at_, bits, le, F,
                    )
                }))
            },
        )
        .and_then(|x| x)
        .map_err(at_hook(self.plan, &l.name, sum_hook(c)))
    }

    /// Puts the checksum of a late check into its transformed data, which
    /// it transforms again.
    ///
    /// # Arguments
    ///
    /// * `c` - The check, which is late.
    ///
    /// # Errors
    ///
    /// The runtime's, if the bits it covers aren't all written or the
    /// transform fails.
    fn late_patch(&mut self, c: &Check) -> CodecResult<()> {
        let l = c.local.get(self.plan.recs());
        let Encoding::Int(e) = &l.vt().enc else {
            unreachable!("an integer")
        };
        let late = c.late.as_ref().expect("a late check").get(self.plan.recs());
        let at_ = self.ws.computed[l.id as usize];
        if at_ == ABSENT {
            // Its field isn't there, and so nothing is computed.
            return Ok(());
        }
        let (start, end) = region(c, &self.ws.marks, at_, self.w.packet_end());
        let t = late.start as usize;
        let ts = self.ws.tstart[t];
        let (spec, _sum) = checksum_spec(&c.spec, &self.ws.vals)
            .map_err(at(self.plan, &l.name))?;
        let f = binary_to(&late.encode, &self.ws.vals)
            .map_err(at(self.plan, &l.name))?;
        let plain = &self.ws.tbufs[t][..self.ws.kept[t]];
        self.w
            .patch_transformed_checksum(
                &spec,
                start,
                end,
                plain,
                at_ - ts,
                e.bits as u32,
                matches!(e.order, Order::Le),
                ts,
                f.f,
                late.raw.unwrap_or(0) as usize,
                late.out_cap.max(0) as usize,
                F,
            )
            .map_err(at(self.plan, &l.name))
    }

    /// Writes the items of an alternative whose criteria hold: where it is,
    /// or, for one laid over others, from where its group starts, checking
    /// that its bits agree with theirs.
    ///
    /// # Arguments
    ///
    /// * `c`      - The alternative.
    /// * `start`  - Where its group starts and where the furthest taken
    ///              so far ends, for one laid over others.
    /// * `alts`   - What the walk knows of the groups; gets where it ends.
    /// * `where_` - The container it is in, for errors.
    ///
    /// # Errors
    ///
    /// As [`Enc::items`]', or BadOverlay if its bits differ from those of
    /// one laid before it.
    fn alternative(
        &mut self,
        c: &Cond,
        start: Option<(usize, usize)>,
        alts: &mut Alts,
        where_: &str,
    ) -> CodecResult<()> {
        let Some((s, far)) = start else {
            return self.items(&c.items, where_);
        };
        self.w
            .overlay_open(s, far, &mut self.ws.overlay)
            .map_err(at(self.plan, where_))?;
        self.items(&c.items, where_)?;
        let far = self
            .w
            .overlay_close(s, far, &self.ws.overlay, F)
            .map_err(at(self.plan, where_))?;
        alts.reached(far);
        Ok(())
    }

    /// Writes a transformed container: its items, then what its encoding
    /// algorithm makes of them.
    ///
    /// # Arguments
    ///
    /// * `t`      - The transformed container.
    /// * `where_` - The container it is in, for errors.
    ///
    /// # Errors
    ///
    /// As [`Enc::items`]', or the runtime's if the transform fails.
    fn transform(&mut self, t: &Transform, where_: &str) -> CodecResult<()> {
        let start = self.w.position();
        let i = t.start as usize;
        self.ws.tstart[i] = start;
        self.items(&t.items, where_)?;
        for c in &t.patches {
            self.patch(c.get(self.plan.recs()), true)?;
        }
        if t.keeps {
            // For checks of what follows it, which are late.
            let mut buf = std::mem::take(&mut self.ws.tbufs[i]);
            buf.clear();
            buf.resize(t.cap.max(0) as usize, 0);
            let n = self.w.copy_out(start, &mut buf, F);
            self.ws.tbufs[i] = buf;
            self.ws.kept[i] = n.map_err(at(self.plan, &t.name))?;
        }
        let raw = match &t.dyn_ {
            Some(d) => Some(
                size_of(d, &self.ws.vals, OUTER)
                    .map_err(at(self.plan, &t.name))?,
            ),
            None => t.raw.map(|r| r as usize),
        };
        let cap = t.out_cap.max(0) as usize;
        let vals = &self.ws.vals;
        let w = &mut self.w;
        call_hook(
            &t.encode,
            &t.encode_inputs,
            vals,
            w,
            pick!(BinaryToIn),
            |w, g, i| {
                let f = |d: &[u8], o: &mut [u8]| g(i, d, o);
                w.transform_with(start, Some(f), raw, cap, F)
            },
            |w| {
                Ok(binary_to(&t.encode, vals)
                    .and_then(|f| w.transform(start, f.f, raw, cap, F)))
            },
        )
        .and_then(|x| x)
        .map_err(at(self.plan, &t.name))
    }

    /// Writes items.
    ///
    /// # Arguments
    ///
    /// * `items`  - The items.
    /// * `where_` - The container they are in, for errors.
    ///
    /// # Errors
    ///
    /// As `write_val`'s, Missing for an absent value its condition
    /// requires, or Mismatch if criteria don't hold.
    fn items(&mut self, items: &[Item], where_: &str) -> CodecResult<()> {
        let mut alts = Alts::default();
        for (i, it) in items.iter().enumerate() {
            self.group_ended(items, i)?;
            if let Some((_, far)) = alts.ended(Some(it)) {
                self.w.seek(far, 0, F).map_err(at(self.plan, where_))?;
            }
            match it {
                Item::Seek(s) => {
                    let off = seek_offset(s, &self.ws.vals)
                        .map_err(at(self.plan, where_))?;
                    match s.from_start {
                        None if s.ahead => {
                            let p = self.w.position();
                            self.w.seek_ahead(p, off, F)
                        }
                        None => self.w.skip(off, F),
                        Some(m) => {
                            let at_ = self.mark(m);
                            if s.ahead {
                                self.w.seek_ahead(at_, off, F)
                            } else {
                                self.w.seek(at_, off, F)
                            }
                        }
                    }
                    .map_err(at(self.plan, where_))?;
                }
                Item::Mark(m) => {
                    self.ws.marks[m.id as usize] = self.w.position()
                }
                Item::Fixed(f) => {
                    let (n, gap) = fixed_run(f, &self.ws.vals)
                        .map_err(at(self.plan, where_))?;
                    for i in 0..n {
                        if i != 0 {
                            self.w.zeros(gap).map_err(at(self.plan, where_))?;
                        }
                        for (b, v) in f.parts() {
                            self.w
                                .be(b as u32, v)
                                .map_err(at(self.plan, where_))?;
                        }
                    }
                }
                Item::Pad(p) => self
                    .w
                    .zeros(p.bits as usize)
                    .map_err(at(self.plan, where_))?,
                // Checked once the checks are.
                Item::Require(q) if q.late => {}
                Item::Require(q) => {
                    let got = require(
                        self.plan,
                        &q.criteria,
                        &self.ws.vals,
                        &q.container,
                        &q.text,
                    );
                    if got.is_err() {
                        self.ws.fault =
                            require_fault(self.plan, q, &self.ws.vals);
                    }
                    got?
                }
                Item::Fill(f) => {
                    let n = count_of(&f.size, &self.ws.vals, OUTER)
                        .map_err(at(self.plan, &f.container))?;
                    let e = self.mark(f.start) + n as usize;
                    // As decoding does.
                    if self.w.position() > e && f.fit.bounds() {
                        return Err(at(self.plan, &f.container)(
                            PacketError::BadSize { field: F },
                        ));
                    }
                    if f.fit.pads() {
                        let p = e.saturating_sub(self.w.position());
                        self.w.zeros(p).map_err(at(self.plan, where_))?;
                    }
                }
                // Only the first alternative of an ordered group whose
                // criteria hold is there.
                Item::Cond(c) if alts.skipped(c) => {}
                Item::Cond(c) => {
                    let ok = cond_holds(c, &self.ws.vals)
                        .map_err(at(self.plan, where_))?;
                    let start = alts.start(c, self.w.position());
                    if ok {
                        alts.take(c);
                        self.alternative(c, start, &mut alts, where_)?;
                    } else {
                        self.excluded(it, c)?;
                    }
                }
                Item::Verify(v) => {
                    self.patch(v.check.get(self.plan.recs()), false)?
                }
                Item::Transform(t) => {
                    self.transform(t.get(self.plan.recs()), where_)?
                }
                Item::TailSeek(t) => {
                    let back = tail_back(t, &self.ws.vals)
                        .map_err(at(self.plan, where_))?;
                    self.w.seek_tail(back);
                }
                Item::TailPad(t) => {
                    let n = count_of(&t.bits, &self.ws.vals, OUTER)
                        .map_err(at(self.plan, where_))?;
                    self.w.zeros(n as usize).map_err(at(self.plan, where_))?
                }
                Item::Segment(g) => {
                    let g = g.get(self.plan.recs());
                    let l = g.local.get(self.plan.recs());
                    let i = l.id as usize;
                    if l.computed() {
                        // A checksum field's: zeros, which the check fills
                        // in at the Mark before it.
                        self.w
                            .zeros(g.bits as usize)
                            .map_err(at(self.plan, where_))?;
                        continue;
                    }
                    if g.first {
                        // Encode the whole value, then write each
                        // segment's bits.
                        let Some(x) = self.ws.vals.val(l.id) else {
                            return Err(at(self.plan, &l.name)(unset(l)));
                        };
                        let t = self.w.stash(g.total as u32);
                        let start = self.w.position();
                        // As a whole value is: a derived one unchecked.
                        let vt = l.vt();
                        let r = if self.ws.derived[i] {
                            write_unchecked(self.w, vt, x, &self.ws.vals, OUTER)
                        } else {
                            write_val(self.w, vt, x, &self.ws.vals, OUTER)
                        };
                        r.map_err(at(self.plan, &l.name))?;
                        self.keep(l, start)?;
                        self.ws.segs[i] =
                            self.w.unstash(t).map_err(at(self.plan, where_))?;
                    }
                    let mask = if g.bits >= 64 {
                        u64::MAX
                    } else {
                        (1u64 << g.bits) - 1
                    };
                    self.w
                        .be(g.bits as u32, (self.ws.segs[i] >> g.shift) & mask)
                        .map_err(at(self.plan, where_))?;
                }
                Item::Value(v) if v.assembled != 0 => {}
                Item::Value(v) => {
                    let l = v.local.get(self.plan.recs());
                    let vt = l.vt();
                    let i = l.id as usize;
                    if let Some(parts) = copy_parts(vt) {
                        self.copies(l, parts)?;
                        continue;
                    }
                    if l.computed() {
                        self.ws.computed[i] = self.w.position();
                        let Encoding::Int(e) = &vt.enc else {
                            unreachable!("an integer")
                        };
                        self.w
                            .zeros(e.bits as usize)
                            .map_err(at(self.plan, where_))?;
                        continue;
                    }
                    let Some(x) = self.ws.vals.val(l.id) else {
                        return Err(at(self.plan, &l.name)(unset(l)));
                    };
                    let start = self.w.position();
                    let r = if self.ws.derived[i] {
                        write_unchecked(self.w, vt, x, &self.ws.vals, OUTER)
                    } else {
                        write_val(self.w, vt, x, &self.ws.vals, OUTER)
                    };
                    r.map_err(at(self.plan, &l.name))?;
                    self.keep(l, start)?;
                }
                _ => unreachable!("a supported item"),
            }
        }
        self.group_ended(items, items.len())?;
        if let Some((_, far)) = alts.ended(None) {
            self.w.seek(far, 0, F).map_err(at(self.plan, where_))?;
        }
        Ok(())
    }

    /// Checks the values a group of alternatives left out, with
    /// [`Enc::not_chosen`], if one ends just before an item.
    ///
    /// # Arguments
    ///
    /// * `items` - The items.
    /// * `i`     - The item's place in them; their number after the last.
    ///
    /// # Errors
    ///
    /// As [`Enc::not_chosen`]'s.
    fn group_ended(&self, items: &[Item], i: usize) -> CodecResult<()> {
        let g = match i.checked_sub(1).map(|p| group_of(&items[p])) {
            Some(g) if g != 0 => g,
            _ => return Ok(()),
        };
        if items.get(i).map(group_of) == Some(g) {
            return Ok(());
        }
        let mut s = i - 1;
        while s > 0 && group_of(&items[s - 1]) == g {
            s -= 1;
        }
        self.not_chosen(&items[s..i])
    }

    /// Writes a list of copies of a repeated container, each by the copy's
    /// entries.
    ///
    /// # Arguments
    ///
    /// * `l`     - The list's Local.
    /// * `parts` - Its encoding, as [`copy_parts`] gives it.
    ///
    /// # Errors
    ///
    /// BadSize if the list's length isn't its count, the runtime's, or
    /// Mismatch if a copy's criteria don't hold.
    fn copies(
        &mut self,
        l: &Local,
        parts: (&ArrayEnc, &AggregateEnc, &CopyBody),
    ) -> CodecResult<()> {
        let (e, g, body) = parts;
        // A copy whose every member it is fixed at has no slot, so no
        // copy can be set: each holds only what it is fixed at, and the
        // count alone says how many there are.
        let all_fixed = g.members.iter().all(|m| m.fixed.is_some());
        let fail = at(self.plan, &l.name);
        let outer = self.copy_given;
        self.copy_given = self.given(l);
        // The list, out of the values while its copies' values are set.
        let list = self.ws.vals.take(l.id);
        let got = (|| {
            let Val::Arr(all, used) = &list else {
                return Err(fail(unset(l)));
            };
            let n = count_of(&e.count, &self.ws.vals, OUTER).map_err(&fail)?;
            // Under repeat-encode:same-value one value is given for every
            // copy.
            let want = given_len(e, n);
            let used = match *used {
                0 if all_fixed && want <= all.len() => want,
                u => u,
            };
            if used != want {
                return Err(fail(PacketError::BadSize { field: F }));
            }
            let where_ = e.elem.key.as_str();
            let each = all[..used].iter().cycle().take(n as usize);
            for (i, c) in each.enumerate() {
                if i > 0 && !matches!(e.gap, Count::Int(0)) {
                    let gap = count_of(&e.gap, &self.ws.vals, OUTER)
                        .map_err(at(self.plan, where_))?;
                    self.w.skip(gap, F).map_err(at(self.plan, where_))?;
                }
                scatter(c, &body.fields, &mut self.ws.vals, self.plan.recs());
                self.items(&body.items, where_)?;
            }
            Ok(())
        })();
        self.ws.vals.put(l.id, list);
        self.copy_given = outer;
        got
    }

    /// Writes the entries of a node's bases and then its own.
    ///
    /// # Arguments
    ///
    /// * `n` - The node.
    ///
    /// # Errors
    ///
    /// As [`Enc::items`]'.
    fn chain(&mut self, n: &Shared<Node>) -> CodecResult<()> {
        let m = n.get(self.plan.recs());
        if let Some(b) = &m.base {
            self.chain(b)?;
        }
        self.items(&m.items, &m.key)
    }
}

/// Says whether a term reads a field of a packet.
///
/// # Arguments
///
/// * `t`  - The term.
/// * `n`  - The packet.
/// * `fz` - The records of the mission's model.
///
/// # Returns
///
/// Whether it does.
fn reads_field(t: &Term, n: &Node, fz: &Records) -> bool {
    let field = |l: &Shared<Local>| n.fields.iter().any(|f| f.1.same(l));
    match t {
        Term::Criterion(c) => {
            let c = c.get(fz);
            c.tried(false).chain(c.tried(true)).any(|l| field(&l))
        }
        Term::Custom(c) => c.get(fz).inputs.iter().any(|i| match i {
            Input::Value(l, ..) => field(l),
            Input::Const(_) => false,
        }),
        Term::AllOf(a) => a.get(fz).terms.iter().any(|x| reads_field(x, n, fz)),
        Term::AnyOf(a) => a.get(fz).terms.iter().any(|x| reads_field(x, n, fz)),
    }
}

/// Checks the criteria of a node and its bases that read a checksum
/// field, and the RestrictionCriteria of its included containers that do,
/// once its checks are verified or written (`--resolve-open
/// check-criteria:computed`).
///
/// # Arguments
///
/// * `plan` - The plan, which numbers the names errors are about.
/// * `m`    - The packet, or one of its bases.
/// * `vals` - Its values, the checksum fields' among them.
///
/// # Errors
///
/// Mismatch, if one doesn't hold.
fn check_criteria(
    plan: &Plan,
    m: &Shared<Node>,
    vals: &Values,
) -> CodecResult<()> {
    let recs = plan.recs();
    let mm = m.get(recs);
    if let Some(b) = &mm.base {
        check_criteria(plan, b, vals)?;
    }
    for (i, c) in mm.criteria.iter().enumerate() {
        if c.reads_check(recs) {
            require_term(plan, c, i, vals, &mm.key)?;
        }
    }
    // Late ones are only at the top of a container's entries.
    for it in &mm.items {
        if let Item::Require(q) = it {
            if q.late {
                require(plan, &q.criteria, vals, &q.container, &q.text)?;
            }
        }
    }
    Ok(())
}

/// Checks the criteria of a node and its bases that read the packet's
/// fields: before anything is written, those that read no raw value, and
/// after, those that do.
///
/// # Arguments
///
/// * `plan`  - The plan, which numbers the names errors are about.
/// * `m`     - The node, or one of its bases.
/// * `n`     - The packet.
/// * `vals`  - Its values.
/// * `after` - Whether the packet's values are written.
///
/// # Errors
///
/// Mismatch, if one doesn't hold.
fn field_criteria(
    plan: &Plan,
    m: &Shared<Node>,
    n: &Node,
    vals: &Values,
    after: bool,
) -> CodecResult<()> {
    let mm = m.get(plan.recs());
    if let Some(b) = &mm.base {
        field_criteria(plan, b, n, vals, after)?;
    }
    // The packet's own criteria, its assignments that a command derived
    // from it would replace, follow its criteria in the plan's numbering.
    // Those that read a field are of an argument the assignment leaves
    // part of to the program, such as an element of an array whose size
    // is known only when the command is sent (undefined 175).
    let own: &[Term] = if std::ptr::eq(mm, n) {
        &mm.own_criteria
    } else {
        &[]
    };
    for (i, c) in mm.criteria.iter().chain(own).enumerate() {
        if reads_field(c, n, plan.recs())
            && !c.reads_check(plan.recs())
            && c.checked_after(plan.recs()) == after
        {
            require_term(plan, c, i, vals, &mm.key)?;
        }
    }
    Ok(())
}

/// Encodes a concrete packet from the values in a workspace: its fields'
/// values must be there; those its inheritance fixes and the sizes it
/// computes are put there.
///
/// # Arguments
///
/// * `n`    - The packet, which the plan says it can run.
/// * `plan` - The plan.
/// * `ws`   - The storage, holding the fields' values.
/// * `out`  - The buffer the bytes go to.
///
/// # Returns
///
/// The bytes.
///
/// # Errors
///
/// As `write_val`'s, Missing for an absent value that must be there, or
/// Mismatch if criteria don't hold.
pub fn encode<'b>(
    n: &Shared<Node>,
    plan: &Plan,
    ws: &mut Workspace,
    out: &'b mut Buffer,
) -> CodecResult<&'b [u8]> {
    let nb = n.get(plan.recs());
    let rules = Rules {
        skip_raw_range: ws.skip_raw_range,
        ..plan.rules
    };
    ws.vals.prepare(&plan.hooks, rules);
    ws.fault = None;
    need_hooks(nb, plan)?;
    for (l, lit) in &nb.fixed.0 {
        let l = l.get(plan.recs());
        // A value a block's step gives in place of an assignment's is
        // sent as the program set it.
        if ws.vals.waives_local(l.id) {
            continue;
        }
        let mut x = ws.vals.take(l.id);
        lit_assign(&mut x, l.vt(), lit);
        ws.vals.put(l.id, x);
        ws.given[l.id as usize] = false;
    }
    // Sizes and counts come from the lengths of what they size.
    ws.derived.fill(false);
    // A computed field that an include condition leaves out stays absent.
    ws.computed.fill(ABSENT);
    for (l, (c, d)) in &nb.derived.0 {
        let (l, c) = (l.get(plan.recs()), c.get(plan.recs()));
        let len = match ws.vals.val(c.id) {
            Some(Val::Arr(_, used)) => *used,
            Some(Val::Bytes(b)) => b.len(),
            Some(Val::Str(s)) => s.len(),
            _ => {
                return Err(at(plan, &c.name)(PacketError::Missing {
                    field: F,
                }))
            }
        };
        if d.positive {
            pk::positive(len, F).map_err(at(plan, &c.name))?;
        }
        let x = pk::size_source(
            len,
            d.slope,
            d.intercept,
            d.unit as u32,
            d.factor as usize,
            F,
        )
        .map_err(at(plan, &c.name))?;
        let vt = l.vt();
        let w = vt.width() as u32;
        let fits = if vt.signed() {
            w >= 64 || (x >= -(1i64 << (w - 1)) && x < (1i64 << (w - 1)))
        } else {
            x >= 0 && (w >= 64 || x < (1i64 << w))
        };
        if !fits {
            return Err(at(plan, &l.name)(PacketError::OutOfRange {
                field: F,
            }));
        }
        ws.vals.put(l.id, Val::Int(x as i128));
        ws.derived[l.id as usize] = true;
        ws.given[l.id as usize] = false;
    }
    field_criteria(plan, n, nb, &ws.vals, false)?;
    let mut w = BitWriter::new(out);
    {
        let mut e = Enc {
            w: &mut w,
            ws,
            plan,
            copy_given: false,
            node: nb,
        };
        e.chain(n)?;
        e.items(&n.get(plan.recs()).own_items, &n.get(plan.recs()).key)?;
        field_criteria(plan, n, nb, &e.ws.vals, true)?;
        // Late checks first: transforming their data again changes what
        // the others cover.
        for c in &nb.checks {
            if c.get(plan.recs()).late.is_some() {
                e.late_patch(c.get(plan.recs()))?;
            }
        }
        for c in &nb.checks {
            e.patch(c.get(plan.recs()), false)?;
        }
        // Criteria on checksum fields read what the checks wrote.
        for c in &nb.checks {
            let l = c.get(plan.recs()).local.get(plan.recs());
            let at_ = e.ws.computed[l.id as usize];
            if let (Encoding::Int(x), false) = (&l.vt().enc, at_ == ABSENT) {
                let le = matches!(x.order, Order::Le);
                let v = read_back(e.w, at_, x.bits as u32, le);
                let mut d = e.ws.vals.take(l.id);
                put_int(&mut d, l.vt(), i128::from(v));
                e.ws.vals.put(l.id, d);
            }
        }
        check_criteria(plan, n, &e.ws.vals)?;
    }
    Ok(out.as_bytes())
}

/// Gives how many elements an array to be encoded must hold: one, for
/// copies that encoding writes one value into, under `--resolve-open
/// repeat-encode:same-value`; else as many as its count.
///
/// # Arguments
///
/// * `e` - The array's encoding.
/// * `n` - Its count.
///
/// # Returns
///
/// The number of elements.
fn given_len(e: &ArrayEnc, n: i64) -> usize {
    if e.same {
        1
    } else {
        n as usize
    }
}

/// Puts a literal of the document into a value's storage.
///
/// # Arguments
///
/// * `dst` - The storage.
/// * `vt`  - The value's type.
/// * `lit` - The literal.
pub fn lit_assign(dst: &mut Val, vt: &VType, lit: &Lit) {
    match (vt.kind.as_str(), lit) {
        // Never reached from a mission: a float type's literals are
        // Lit::Float wherever tcs-xtce makes them (criteria::literal, the
        // JSON and text readers). to_f64 never fails, so the NaN is never
        // used; it gives the nearest double, as a float holds any number.
        ("float", Lit::Int(i)) => {
            *dst = Val::Float(i.to_f64().unwrap_or(f64::NAN))
        }
        ("float", Lit::Float(x)) => *dst = Val::Float(*x),
        ("int" | "enum", Lit::Int(i)) if vt.wide() => {
            put_big(dst, crate::dynxtce::wide::from_big(i).unwrap_or_default())
        }
        ("enum", Lit::Int(i)) => *dst = Val::Enum(i.to_i64().unwrap_or(0)),
        (_, Lit::Int(i)) => *dst = Val::Int(i.to_i128().unwrap_or(0)),
        (_, Lit::Float(x)) => *dst = Val::Float(*x),
        (_, Lit::Bool(b)) => *dst = Val::Bool(*b),
        (_, Lit::Str(s)) => match dst {
            Val::Str(d) => {
                d.clear();
                d.push_str(s);
            }
            _ => *dst = Val::Str(s.clone()),
        },
        (_, Lit::Bytes(b)) => match dst {
            Val::Bytes(d) => {
                d.clear();
                d.extend_from_slice(b);
            }
            _ => *dst = Val::Bytes(b.clone()),
        },
        (_, Lit::Array(items)) => {
            let Encoding::Array(a) = &vt.enc else {
                return;
            };
            if !matches!(dst, Val::Arr(..)) {
                *dst = template(vt);
            }
            if let Val::Arr(v, n) = dst {
                if v.len() < items.len() {
                    v.resize(items.len(), template(&a.elem));
                }
                for (x, l) in v.iter_mut().zip(items) {
                    lit_assign(x, &a.elem, l);
                }
                *n = items.len();
            }
        }
        (_, Lit::Aggregate(vals)) => {
            let Encoding::Aggregate(e) = &vt.enc else {
                return;
            };
            if !matches!(dst, Val::Agg(_)) {
                *dst = template(vt);
            }
            if let Val::Agg(ms) = dst {
                for ((x, l), m) in ms.iter_mut().zip(vals).zip(&e.members) {
                    if let Some(l) = l {
                        lit_assign(x, &m.vtype, l);
                    }
                }
            }
        }
    }
}

// --- describing --------------------------------------------------------

/// Writes a value's canonical text, as generated code's Display does.
///
/// # Arguments
///
/// * `vt`  - Its type.
/// * `v`   - The value.
/// * `out` - Where the text goes; what writing to it gives is ignored,
///           as a String and the comparison of a constant's value
///           (undefined 176) never fail.
pub fn describe<W: std::fmt::Write + ?Sized>(vt: &VType, v: &Val, out: &mut W) {
    match (&vt.enc, v) {
        (Encoding::Aggregate(e), Val::Agg(ms)) => {
            let _ = out.write_char('{');
            for (i, (m, x)) in e.members.iter().zip(ms).enumerate() {
                if i > 0 {
                    let _ = out.write_str(", ");
                }
                let _ = out.write_str(&m.ident);
                let _ = out.write_char('=');
                match x.held() {
                    Some(x) => describe(&m.vtype, x, out),
                    None => {
                        let _ = out.write_str("none");
                    }
                }
            }
            let _ = out.write_char('}');
        }
        (Encoding::Array(e), Val::Arr(all, used)) => {
            let es = &all[..*used];
            let _ = out.write_char('[');
            for (i, x) in es.iter().enumerate() {
                if i > 0 {
                    let _ = out.write_str(", ");
                }
                describe(&e.elem, x, out);
            }
            let _ = out.write_char(']');
        }
        (_, Val::Float(x)) => {
            let _ = pk::describe_f64(*x, out);
        }
        (_, Val::Str(s)) => {
            let _ = pk::describe_str(s, out);
        }
        (_, Val::Bytes(b)) => {
            let _ = pk::describe_bytes(b, out);
        }
        (_, Val::Enum(x)) => {
            let _ = tcsxtce::scan::describe_enum(&vt.labels, *x, out);
        }
        (_, Val::Int(x)) => {
            let _ = write!(out, "{x}");
        }
        (_, Val::Big(x)) => match crate::dynxtce::wide::to_i64(x) {
            // A label's values are i64s, so a wider value has none.
            Some(v) if vt.kind == "enum" => {
                let _ = tcsxtce::scan::describe_enum(&vt.labels, v, out);
            }
            _ => {
                let _ = write!(out, "{}", crate::dynxtce::wide::to_big(x));
            }
        },
        (_, Val::Bool(b)) => {
            let _ = write!(out, "{b}");
        }
        (_, Val::RawInt(x)) => {
            let _ = write!(out, "{x}");
        }
        (_, Val::RawBig(x)) => {
            let _ = write!(out, "{}", crate::dynxtce::wide::to_big(x));
        }
        (_, Val::RawU128(x)) => {
            let _ = write!(out, "{x}");
        }
        (_, Val::RawFloat(x)) => {
            let _ = pk::describe_f64(*x, out);
        }
        _ => {
            let _ = out.write_char('?');
        }
    }
}

/// Writes a decoded packet's canonical text, as generated code's Display
/// does: its name, then each field and its value.
///
/// # Arguments
///
/// * `d`  - The decoded packet.
/// * `ws` - The workspace it was decoded into.
///
/// # Returns
///
/// The text.
pub fn describe_packet(d: &Decoded, ws: &Workspace) -> String {
    let n = d.node.get(ws.vals.recs());
    let mut out = format!("{}{{", n.ident);
    for (i, (name, l)) in n.fields.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        out.push_str(name);
        out.push('=');
        let l = l.get(ws.vals.recs());
        match ws.vals.val(l.id) {
            Some(v) => describe(l.vt(), v, &mut out),
            None => out.push_str(pk::DESCRIBE_NONE),
        }
    }
    out.push('}');
    out
}

/// Finds the include condition that a decoder fails with Undecodable on
/// that compares a value, those inside others and inside transforms too,
/// for [`Dec::never_holds`].
///
/// # Arguments
///
/// * `items` - The items.
/// * `lc`    - The value.
/// * `recs`  - The records of the model.
///
/// # Returns
///
/// The first such condition, in packet order, if there is one.
fn reading_cond<'i>(
    items: &'i [Item],
    lc: &Shared<Local>,
    recs: &'i Records,
) -> Option<&'i Cond> {
    for it in items {
        let found = match it {
            Item::Cond(c) => {
                let reads = c.forward
                    && c.criteria
                        .iter()
                        .flat_map(|t| t.locals(recs))
                        .any(|l| l.same(lc));
                if reads {
                    return Some(c);
                }
                reading_cond(&c.items, lc, recs)
            }
            Item::Transform(t) => reading_cond(&t.get(recs).items, lc, recs),
            _ => None,
        };
        if found.is_some() {
            return found;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use num_bigint::BigInt;
    use std::cmp::Ordering::{Equal, Greater, Less};

    /// Compares a float value with a whole literal, as a comparison would.
    ///
    /// # Arguments
    ///
    /// * `a` - The float.
    /// * `b` - The literal's integer.
    ///
    /// # Returns
    ///
    /// How the value compares with the literal.
    fn cmp(a: f64, b: BigInt) -> Option<std::cmp::Ordering> {
        let enc = Encoding::Int(crate::model::IntEnc {
            bits: 64,
            encoding: "unsigned".into(),
            order: Order::Be,
            lsb: false,
        });
        let vt = VType::new("/S/T", "T", "int", enc);
        cmp_lit(&Val::Float(a), &vt, &Lit::Int(b))
    }

    #[test]
    fn a_float_compares_with_a_whole_literal_exactly() {
        // 2^53 + 1 is no double: rounded to one it equalled 2^53.
        let two53 = BigInt::from(1u64 << 53);
        assert_eq!(cmp(9007199254740992.0, &two53 + 1), Some(Less));
        assert_eq!(cmp(9007199254740992.0, two53.clone()), Some(Equal));
        assert_eq!(cmp(9007199254740992.0, &two53 - 1), Some(Greater));
        // An infinity is beyond every integer, even one past a double's
        // range, which rounded to an infinity too.
        let huge = BigInt::from(10).pow(400);
        assert_eq!(cmp(f64::INFINITY, huge.clone()), Some(Greater));
        assert_eq!(cmp(f64::NEG_INFINITY, -huge.clone()), Some(Less));
        assert_eq!(cmp(f64::MAX, huge), Some(Less));
        // The fraction decides between a float and its whole part.
        assert_eq!(cmp(2.5, BigInt::from(2)), Some(Greater));
        assert_eq!(cmp(-2.5, BigInt::from(-2)), Some(Less));
        assert_eq!(cmp(-0.5, BigInt::from(0)), Some(Less));
        assert_eq!(cmp(-0.0, BigInt::from(0)), Some(Equal));
        assert_eq!(cmp(f64::NAN, BigInt::from(0)), None);
    }
}
