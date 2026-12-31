//! The run-time codec's interface for programs: values as [`Datum`]s,
//! the current value of every slot in a [`Store`], and packing and
//! unpacking packets between bytes and a store, as
//! `docs/runtime-codec-design.rst` describes.
//!
//! A packet's values map to slots in the order the lookups make them: a
//! scalar's one slot, an aggregate's members in order, and an array's
//! elements, the last index fastest. An array whose count varies has a
//! slot for each element it may hold; unpacking leaves those past its
//! count without a value, and packing takes its elements up to the first
//! slot without one.
//!
//! A store and a scratch get all the storage they need when they are
//! made, each string, binary value and array the room its largest value
//! needs, so packing, unpacking, setting and committing allocate nothing,
//! except for the message of an error.

use std::fmt;
use std::sync::Arc;
use std::sync::Mutex;

use crate::buffer::Buffer;
use crate::dump::Shared;
use crate::model::{Count, Encoding, Lit, Local, Node, VType};
use crate::packet::{Derived, PacketError};
use crate::setting::Spelling;
use tcsxtce::flat::text::Text;

use crate::dynxtce::interp::{
    self, assign, CodecError, Hooked, Look, Val, Values, Workspace,
};
use crate::dynxtce::{
    alarms, cvt::CvtLook, cvt::Validity, wide::WideInt, AlarmLevel, Mission,
    Monitor, NodeId, SlotId, Slots, Unit, View,
};

/// A value of a slot, as a program gives and reads it: an engineering
/// value, after calibration.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum Datum<'s> {
    /// An integer of up to 128 bits.
    Int(i128),
    /// An integer of more than 128 bits.
    Big(&'s WideInt),
    /// An unsigned integer of 2^127 or more, up to 128 bits, which `Int`
    /// can't hold: how a raw value of an unsigned 128-bit integer
    /// encoding is given while it is packed, for a value whose
    /// engineering value isn't a wide integer, such as a float. Accepted
    /// wherever `Big` is.
    UInt(u128),
    /// A float.
    Float(f64),
    /// An enumeration's value; its label is in the type.
    Enum(i128),
    /// A boolean.
    Bool(bool),
    /// A string.
    Str(&'s str),
    /// Binary data.
    Binary(&'s [u8]),
    /// A time, in seconds: since its epoch for an absolute time, and as a
    /// duration for a relative one (see [`crate::dynxtce::Type::time`]).
    Time(f64),
}

/// A slot's raw value, as [`Store::get_raw`] gives it.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum RawValue<'s> {
    /// The raw value.
    Value(Datum<'s>),
    /// Nothing has set the slot.
    Unset,
    /// The slot holds an engineering value whose raw value only encoding
    /// works out, a calibrated value's or a time's, given with
    /// [`Store::set`] or by its initialValue: it has none until a packet
    /// holding it is unpacked into the store, or [`Store::set_raw`] gives
    /// it one. This is not a fault: packing still encodes the value.
    NotYetEncoded,
}

impl<'s> RawValue<'s> {
    /// Gives the raw value, if the slot has one.
    ///
    /// # Returns
    ///
    /// The value, or `None` for [`RawValue::Unset`] and
    /// [`RawValue::NotYetEncoded`].
    pub fn value(self) -> Option<Datum<'s>> {
        match self {
            RawValue::Value(d) => Some(d),
            RawValue::Unset | RawValue::NotYetEncoded => None,
        }
    }
}

/// What [`Mission::measure`] makes of a packet's first bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Measured {
    /// Too few bytes to tell: at least this many more are needed.
    Need(usize),
    /// The packet is this many bytes long.
    Length(usize),
    /// The bytes can't start a packet of the container.
    Not,
}

/// Why a packet couldn't be packed or unpacked.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum RunError {
    /// What decoding or encoding gave.
    Packet(CodecError),
    /// The packet uses something the codec doesn't run yet, or, for a
    /// mission read without dynamic allocations, a value that would
    /// allocate: the number of the reason, which [`Mission::reason`]
    /// gives the text of.
    Unsupported(u32),
    /// A handle or store of another mission was given.
    Foreign,
    /// The copies or elements of an entry with slots of its own, as a
    /// repeated entry or a parameter's array entry holding some elements
    /// has, were
    /// set so that they can't be packed.
    Copies {
        /// What is wrong with them.
        fault: CopyFault,
        /// The slot it is about.
        slot: SlotId,
        /// The slot it is about it with: see [`CopyFault`].
        other: SlotId,
    },
    /// The program set a value the packet works out from another's size
    /// or count, such as a string's size field, to something else.
    Computed {
        /// The value's slot.
        slot: SlotId,
    },
    /// A value doesn't meet a criterion that its container requires, such
    /// as an argument assignment a copy of a repeated container inherits,
    /// or one the packet fixes and the program set otherwise.
    Requires {
        /// Where the value the criterion reads is.
        place: Place,
        /// The value.
        got: Shown,
        /// The number of the criterion's name, `container: criterion`,
        /// as [`Mission::field_name`] numbers names.
        criterion: u32,
    },
    /// The program set the field of an error check, which `--resolve-open
    /// check-encode:reject` refuses, as XTCE doesn't say who fills it in
    /// (undefined 93).
    CheckGiven {
        /// The field's slot.
        slot: SlotId,
    },
    /// A value a telemetry container's RestrictionCriteria of the node
    /// fixes isn't set, which `--resolve-open
    /// restriction-encode:must-give` and `restriction-encode:reject`
    /// refuse (incomplete 7).
    NotGiven {
        /// The value's slot.
        slot: SlotId,
        /// The number of the criterion's name, `container: criterion`,
        /// as [`Mission::field_name`] numbers names.
        criterion: u32,
    },
    /// A custom algorithm's input reads the engineering value of a value
    /// the program set raw, and no engineering value of the value's type
    /// gives that raw value, so the input has none to read.
    RawInput {
        /// Where the value is.
        place: Place,
        /// The raw value.
        got: Shown,
        /// The number of the input's name, `input NAME of the algorithm
        /// ALGORITHM`, as [`Mission::field_name`] numbers names.
        input: u32,
        /// Why no engineering value gives it: the kind of the codec's
        /// error, as `PacketError::kind` names it, such as `OutOfRange`;
        /// a name rather than the error, which keeps a RunError small.
        why: &'static str,
    },
}

/// Where a value a [`RunError::Requires`] is about is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Place {
    /// A slot.
    Slot(SlotId),
    /// A value with no slot: a scalar of a field of a node kept whole,
    /// or of one copy of it, such as a copy of a container repeated in
    /// two entries, or a member a copy is fixed at.
    Whole {
        /// The node.
        node: NodeId,
        /// The field's Local's number.
        field: i64,
        /// The copy, for a field holding copies of a repeated container.
        copy: Option<usize>,
        /// The scalar's place among all those of the field, or of the
        /// copy, those of members a copy is fixed at included.
        at: usize,
    },
}

/// A value an error shows: a scalar's own, kept in the error, or word
/// that it is text, which [`Mission::describe_in`] reads from the store
/// or scratch, so that failing copies nothing.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum Shown {
    /// An integer or enumeration's value.
    Int(i128),
    /// A float's or time's value.
    Float(f64),
    /// A boolean's value.
    Bool(bool),
    /// A string or binary value, read where it is when it is shown.
    Text,
    /// No value, or one of another kind, such as a wider integer.
    Absent,
}

/// Where values an error is about are kept, for
/// [`Mission::describe_in`].
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub enum Source<'a> {
    /// A store, which packing read.
    Store(&'a Store),
    /// A scratch, which unpacking filled.
    Scratch(&'a Scratch),
}

/// The most characters, or bytes of text not of UTF-8, a message shows of
/// a string or binary value.
const SHOWN_CHARS: usize = 50;

/// Gives what an error shows of a value.
///
/// # Arguments
///
/// * `v` - The value, if there is one.
///
/// # Returns
///
/// What it shows.
pub(crate) fn shown(v: Option<&Val>) -> Shown {
    match v.map(to_datum) {
        Some(Datum::Int(x) | Datum::Enum(x)) => Shown::Int(x),
        Some(Datum::Float(x) | Datum::Time(x)) => Shown::Float(x),
        Some(Datum::Bool(b)) => Shown::Bool(b),
        Some(Datum::Str(_) | Datum::Binary(_)) => Shown::Text,
        _ => Shown::Absent,
    }
}

/// Writes text for a message: its first [`SHOWN_CHARS`] characters, then
/// `...` if there are more; bytes not of UTF-8, the first
/// [`SHOWN_CHARS`] of them, escaped as `\xff`, then `...` if there are
/// more.
///
/// # Arguments
///
/// * `b` - The text's bytes.
/// * `f` - Where it goes.
///
/// # Errors
///
/// What writing to `f` gives.
fn write_text(b: &[u8], f: &mut dyn fmt::Write) -> fmt::Result {
    match std::str::from_utf8(b) {
        Ok(t) => {
            let mut cs = t.char_indices();
            match cs.nth(SHOWN_CHARS) {
                Some((end, _)) => write!(f, "\"{}...\"", &t[..end]),
                None => write!(f, "\"{t}\""),
            }
        }
        Err(_) => {
            let n = b.len().min(SHOWN_CHARS);
            write!(f, "b\"{}", b[..n].escape_ascii())?;
            let more = if b.len() > n { "..." } else { "" };
            write!(f, "{more}\"")
        }
    }
}

/// What is wrong with the copies or elements of an entry that has slots
/// of its own, when packing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CopyFault {
    /// `slot`, of a later copy, is set, but `other`, of an earlier copy
    /// with nothing set, isn't: the copies packed are those set from the
    /// first, with none left out.
    Gap,
    /// `slot` has no value, but `other`, of the same copy, has one: a
    /// copy is set whole or not at all.
    Partial,
    /// `slot`, the count or ending index the packet gives the entry,
    /// is set, but not to what the copies set from `other`, the entry's
    /// first slot, give.
    Count,
}

// Without its mission, an error holds only the numbers the mission gives
// its names; Mission::describe and Mission::write_error name them, as the
// document does. Display says what each number is, and how to name it.
impl fmt::Display for RunError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        /// What each message without names ends with.
        const NAME: &str = "Mission::describe gives the names";
        match self {
            RunError::Packet(e) => write!(
                f,
                "{} (field number {} of the mission; {NAME})",
                e.error, e.field
            ),
            RunError::Unsupported(w) => write!(
                f,
                "not supported yet: the mission's reason number {w} \
                 (Mission::describe gives its text)"
            ),
            RunError::Foreign => {
                f.write_str("a handle or store of another mission")
            }
            RunError::Copies { fault, slot, other } => {
                let (s, o) = (slot.index, other.index);
                match fault {
                    CopyFault::Gap => write!(
                        f,
                        "a value of a later copy is set, but none of an \
                         earlier copy is: copies are packed from the \
                         first, with none left out (slot numbers {s} and \
                         {o} of the mission; {NAME})"
                    ),
                    CopyFault::Partial => write!(
                        f,
                        "a member of a copy has no value, but another of \
                         the same copy has: set every member of a copy, or \
                         none (slot numbers {s} and {o} of the mission; \
                         {NAME})"
                    ),
                    CopyFault::Count => write!(
                        f,
                        "a count is set, but not to the number of copies \
                         set (slot numbers {s} and {o} of the mission; \
                         {NAME})"
                    ),
                }
            }
            RunError::Computed { slot } => write!(
                f,
                "a value is set, but not to what the packet works out from \
                 the size or count it gives (slot number {} of the \
                 mission; {NAME})",
                slot.index
            ),
            RunError::Requires {
                place, criterion, ..
            } => {
                let what = match place {
                    Place::Slot(_) => "slot",
                    Place::Whole { .. } => "field",
                };
                let n = match place {
                    Place::Slot(slot) => slot.index as i64,
                    Place::Whole { field, .. } => *field,
                };
                write!(
                    f,
                    "a value doesn't meet a criterion its container \
                     requires ({what} number {n} and criterion number \
                     {criterion} of the mission; {NAME})"
                )
            }
            RunError::CheckGiven { slot } => write!(
                f,
                "the field of an error check is set, which the mission's \
                 reading of --resolve-open check-encode refuses (slot \
                 number {} of the mission; {NAME})",
                slot.index
            ),
            RunError::NotGiven { slot, criterion } => write!(
                f,
                "a value a criterion of its container fixes isn't set, \
                 which the mission's reading of --resolve-open \
                 restriction-encode refuses (slot number {} and criterion \
                 number {criterion} of the mission; {NAME})",
                slot.index
            ),
            RunError::RawInput { place, input, .. } => {
                let (what, n) = match place {
                    Place::Slot(slot) => ("slot", slot.index as i64),
                    Place::Whole { field, .. } => ("field", *field),
                };
                write!(
                    f,
                    "a value set raw gives no engineering value, which an \
                     algorithm's input reads ({what} number {n} and input \
                     name number {input} of the mission; {NAME})"
                )
            }
        }
    }
}

impl std::error::Error for RunError {}

impl Mission {
    /// Gives the name of the field or container a decoding or encoding
    /// error is about, which the error holds only the number of, so that
    /// failing allocates nothing.
    ///
    /// # Arguments
    ///
    /// * `e` - The error.
    ///
    /// # Returns
    ///
    /// The name, such as `/Demo/Crc`, or `?` for an error of another
    /// mission.
    pub fn field_name(&self, e: &CodecError) -> &str {
        self.plan.name(e.field)
    }

    /// Describes a packing or unpacking error, naming its field.
    ///
    /// # Arguments
    ///
    /// * `e` - The error.
    ///
    /// # Returns
    ///
    /// What it says, as `RunError`'s `Display` does, with the field's
    /// name.
    pub fn describe(&self, e: &RunError) -> String {
        self.describe_as(e, Spelling::Library)
    }

    /// Describes a packing or unpacking error, as [`Mission::describe`]
    /// does, naming any setting the way the caller's front end writes it.
    ///
    /// # Arguments
    ///
    /// * `e`        - The error.
    /// * `spelling` - The front end's terms.
    ///
    /// # Returns
    ///
    /// What it says.
    pub fn describe_as(&self, e: &RunError, spelling: Spelling) -> String {
        let mut s = String::new();
        let _ = self.write_error_in_as(e, None, spelling, &mut s);
        s
    }

    /// Describes a packing or unpacking error, as [`Mission::describe`]
    /// does, with a string or binary value it is about read from where
    /// it is kept.
    ///
    /// # Arguments
    ///
    /// * `e`    - The error.
    /// * `from` - The store packing read, or the scratch unpacking
    ///            filled.
    ///
    /// # Returns
    ///
    /// What it says.
    pub fn describe_in(&self, e: &RunError, from: Source<'_>) -> String {
        self.describe_in_as(e, from, Spelling::Library)
    }

    /// Describes a packing or unpacking error, as
    /// [`Mission::describe_in`] does, naming any setting the way the
    /// caller's front end writes it.
    ///
    /// # Arguments
    ///
    /// * `e`        - The error.
    /// * `from`     - The store packing read, or the scratch unpacking
    ///                filled.
    /// * `spelling` - The front end's terms.
    ///
    /// # Returns
    ///
    /// What it says.
    pub fn describe_in_as(
        &self,
        e: &RunError,
        from: Source<'_>,
        spelling: Spelling,
    ) -> String {
        let mut s = String::new();
        let _ = self.write_error_in_as(e, Some(from), spelling, &mut s);
        s
    }

    /// Describes why a value couldn't be given to a slot, naming the
    /// slot's path.
    ///
    /// # Arguments
    ///
    /// * `e`    - What [`Store::set`] or [`Store::set_raw`] gave.
    /// * `slot` - The slot the value was given for.
    ///
    /// # Returns
    ///
    /// The slot's path, then what the error says; only what it says for
    /// another mission's slot.
    pub fn describe_set(&self, e: &SetError, slot: SlotId) -> String {
        if slot.mission == self.id {
            format!("{}: {e}", self.path_of_slot(slot))
        } else {
            e.to_string()
        }
    }

    /// Writes what a packing or unpacking error says, naming its field,
    /// as [`Mission::describe`] gives it, without allocating.
    ///
    /// # Arguments
    ///
    /// * `e` - The error.
    /// * `f` - Where the text goes.
    ///
    /// # Returns
    ///
    /// Ok.
    ///
    /// # Errors
    ///
    /// What writing to `f` gives.
    pub fn write_error(
        &self,
        e: &RunError,
        f: &mut dyn fmt::Write,
    ) -> fmt::Result {
        self.write_error_in(e, None, f)
    }

    /// Describes a packing or unpacking error into a buffer the caller
    /// supplies, as [`Mission::describe_in`] does, without allocating: for
    /// programs that mustn't allocate once set up, which `Display` and
    /// [`Mission::describe`] may. What doesn't fit is left out, at a
    /// character's end.
    ///
    /// # Arguments
    ///
    /// * `e`    - The error.
    /// * `from` - The store packing read, or the scratch unpacking filled,
    ///            to give a string or binary value it is about; `None` to
    ///            say only that it is text.
    /// * `buf`  - Where the text goes.
    ///
    /// # Returns
    ///
    /// The text that fit, and the bytes the whole text takes, which is
    /// more than `buf` holds if it was cut short.
    pub fn describe_into<'b>(
        &self,
        e: &RunError,
        from: Option<Source<'_>>,
        buf: &'b mut [u8],
    ) -> (&'b str, usize) {
        let mut t = Text::unterminated(buf);
        // Writing to a Text never fails.
        let _ = self.write_error_in(e, from, &mut t);
        let (kept, whole) = t.finish();
        // Only whole characters were kept.
        let text = std::str::from_utf8(kept).unwrap_or("");
        (text, whole)
    }

    /// Writes what a packing or unpacking error says, as
    /// [`Mission::describe_in`] gives it, without allocating.
    ///
    /// # Arguments
    ///
    /// * `e`    - The error.
    /// * `from` - Where a string or binary value it is about is kept, or
    ///            `None` to say only that it is text.
    /// * `f`    - Where the text goes.
    ///
    /// # Returns
    ///
    /// Ok.
    ///
    /// # Errors
    ///
    /// What writing to `f` gives.
    pub fn write_error_in(
        &self,
        e: &RunError,
        from: Option<Source<'_>>,
        f: &mut dyn fmt::Write,
    ) -> fmt::Result {
        self.write_error_in_as(e, from, Spelling::Library, f)
    }

    /// Writes what a packing or unpacking error says, as
    /// [`Mission::write_error_in`] does, naming any setting the way the
    /// caller's front end writes it.
    ///
    /// # Arguments
    ///
    /// * `e`        - The error.
    /// * `from`     - Where a string or binary value it is about is kept,
    ///                or `None` to say only that it is text.
    /// * `spelling` - The front end's terms, such as
    ///                [`Spelling::C`] for the C bridge.
    /// * `f`        - Where the text goes.
    ///
    /// # Returns
    ///
    /// Ok.
    ///
    /// # Errors
    ///
    /// What writing to `f` gives.
    pub fn write_error_in_as(
        &self,
        e: &RunError,
        from: Option<Source<'_>>,
        spelling: Spelling,
        f: &mut dyn fmt::Write,
    ) -> fmt::Result {
        match e {
            RunError::Packet(c) => {
                let name = self.field_name(c);
                // A criterion's name is `container: criterion`.
                match (&c.error, name.split_once(": ")) {
                    (PacketError::Mismatch { .. }, Some((n, t))) => {
                        write!(f, "{n} requires {t}")
                    }
                    // Why the value is left out, the condition that
                    // can't be tested, the value a constant must have or
                    // the parameter the current value table has no value
                    // of is a name of its own; the value a constant was
                    // found to have is the error's own.
                    (
                        PacketError::Excluded { .. }
                        | PacketError::Undecodable { .. }
                        | PacketError::Changed { .. }
                        | PacketError::NoValueYet { .. },
                        _,
                    ) => {
                        let why = self.plan.name(c.detail);
                        let found = c.error.found();
                        crate::packet::write_error_message_as(
                            c.error.kind(),
                            name,
                            why,
                            [&found, &0],
                            spelling,
                            f,
                        )
                        .unwrap_or(Ok(()))
                    }
                    // A custom algorithm that failed is named by the
                    // detail; a criterion's is the message's subject.
                    (PacketError::CriterionFailed { .. }, _) => {
                        let alg = self.plan.name(c.detail);
                        crate::packet::write_error_message_as(
                            c.error.kind(),
                            alg,
                            "",
                            [&0, &0],
                            spelling,
                            f,
                        )
                        .unwrap_or(Ok(()))
                    }
                    (
                        PacketError::AlarmFailed { .. }
                        | PacketError::AlarmLevel { .. }
                        | PacketError::ChecksumFailed { .. },
                        _,
                    ) => {
                        let alg = self.plan.name(c.detail);
                        let (bits, word) = c.error.numbers();
                        crate::packet::write_error_message_as(
                            c.error.kind(),
                            name,
                            alg,
                            [&bits, &word],
                            spelling,
                            f,
                        )
                        .unwrap_or(Ok(()))
                    }
                    // The message names the item as the document does,
                    // in place of the placeholder the error holds; a
                    // setting it names is in the caller's front end's
                    // terms.
                    _ => {
                        let (_, second) = c.error.names();
                        let (bits, word) = c.error.numbers();
                        crate::packet::write_error_message_as(
                            c.error.kind(),
                            name,
                            second,
                            [&bits, &word],
                            spelling,
                            f,
                        )
                        .unwrap_or(Ok(()))
                    }
                }
            }
            RunError::Requires {
                place,
                got,
                criterion,
            } if self.ours(place) => {
                self.write_place(place, f)?;
                let name = self.plan.name(*criterion);
                let (n, t) = name.split_once(": ").unwrap_or((name, "?"));
                if *got == Shown::Absent {
                    return write!(f, " doesn't meet {t}, which {n} requires");
                }
                f.write_str(" is ")?;
                self.write_got(place, got, from, f)?;
                write!(f, ", but {n} requires {t}")
            }
            RunError::RawInput {
                place,
                got,
                input,
                why,
            } if self.ours(place) => {
                self.write_place(place, f)?;
                f.write_str(" is set raw, to ")?;
                self.write_got(place, got, from, f)?;
                let (because, hint) = match *why {
                    "OutOfRange" => (
                        "the value it calibrates to, or the raw value \
                         itself, is outside what the type holds",
                        "; or, if the raw value is outside the type's \
                         ValidRange under \x02--resolve-open \
                         valid-range-domain:raw, give valid-range:accept \
                         to take it",
                    ),
                    "Calibration" => (
                        "no calibrator of the type gives one for it",
                        "; or, if no context calibrator's context holds \
                         and there is no default calibrator, give \
                         \x01--resolve-open context-no-match:raw to take the \
                         raw value as it is",
                    ),
                    _ => ("its calibrator can't turn it into one", ""),
                };
                write!(
                    f,
                    ", which gives no engineering value of its type: \
                     {because}; but {} reads its engineering value. Set it \
                     as an engineering value instead, or to a raw value \
                     that gives one, or have the input read the raw value \
                     (useCalibratedValue=\"false\"){}",
                    self.plan.name(*input),
                    crate::setting::render(hint, spelling)
                )
            }
            RunError::CheckGiven { slot } if slot.mission == self.id => {
                self.write_place(&Place::Slot(*slot), f)?;
                let why = "XTCE doesn't say whether encoding computes an \
                     error check's field or writes the value the program \
                     gives (undefined 93), and so \x02--resolve-open \
                     check-encode:reject refuses a value set for it: leave \
                     it unset to have it computed, or give \x01--resolve-open \
                     check-encode:compute to have one that agrees taken, or \
                     \x01--resolve-open check-encode:caller-value to have \
                     it written as set";
                write!(
                    f,
                    " is set, but it is an error check's field; {}",
                    crate::setting::render(why, spelling)
                )
            }
            RunError::NotGiven { slot, criterion }
                if slot.mission == self.id =>
            {
                self.write_place(&Place::Slot(*slot), f)?;
                let name = self.plan.name(*criterion);
                let (n, t) = name.split_once(": ").unwrap_or((name, "?"));
                let why = if self.resolve.is("restriction-encode", "reject") {
                    "XTCE doesn't say whether encoding fills in a value a \
                     telemetry container's RestrictionCriteria fixes or \
                     needs it given (incomplete 7), which \x02--resolve-open \
                     restriction-encode:reject refuses: set it, or give \
                     \x01--resolve-open restriction-encode:fill-missing to \
                     have it filled in"
                } else {
                    "\x02--resolve-open restriction-encode:must-give needs \
                     each value a telemetry container's RestrictionCriteria \
                     fixes given: set it, \
                     or give \x01--resolve-open \
                     restriction-encode:fill-missing to have it filled in"
                };
                write!(
                    f,
                    " isn't set, though {n} requires {t}; {}",
                    crate::setting::render(why, spelling)
                )
            }
            RunError::Copies { fault, slot, other }
                if slot.mission == self.id && other.mission == self.id =>
            {
                let s = self.path_of_slot(*slot);
                let o = self.path_of_slot(*other);
                match fault {
                    CopyFault::Gap => write!(
                        f,
                        "{s} is set but {o} is not: copies are packed from \
                         the first, with none left out"
                    ),
                    CopyFault::Partial => write!(
                        f,
                        "{s} has no value, but {o} has: set every member of \
                         a copy, or none"
                    ),
                    CopyFault::Count => write!(
                        f,
                        "{s} is set, but not to what the copies set from {o} \
                         on give"
                    ),
                }
            }
            RunError::Unsupported(w) => {
                write!(f, "not supported yet: {}", self.reason_as(*w, spelling))
            }
            RunError::Computed { slot } if slot.mission == self.id => write!(
                f,
                "{} is set, but not to what the packet works out from the \
                 size or count it gives",
                self.path_of_slot(*slot)
            ),
            e => write!(f, "{e}"),
        }
    }

    /// Writes the value an error is about.
    ///
    /// # Arguments
    ///
    /// * `place` - Where it is, which a string or binary value is read
    ///             from.
    /// * `got`   - The value.
    /// * `from`  - Where a string or binary value is kept, or `None` to
    ///             say only that it is text.
    /// * `f`     - Where the text goes.
    ///
    /// # Errors
    ///
    /// What writing to `f` gives.
    fn write_got(
        &self,
        place: &Place,
        got: &Shown,
        from: Option<Source<'_>>,
        f: &mut dyn fmt::Write,
    ) -> fmt::Result {
        match got {
            Shown::Absent => f.write_str("no value"),
            Shown::Int(x) => write!(f, "{x}"),
            Shown::Float(x) => write!(f, "{x}"),
            Shown::Bool(b) => write!(f, "{b}"),
            Shown::Text => match from.and_then(|s| self.text_at(place, s)) {
                Some(b) => write_text(b, f),
                None => f.write_str("a string"),
            },
        }
    }

    /// Says whether a place is of this mission.
    ///
    /// # Arguments
    ///
    /// * `place` - The place.
    ///
    /// # Returns
    ///
    /// Whether it is.
    fn ours(&self, place: &Place) -> bool {
        match place {
            Place::Slot(s) => s.mission == self.id,
            Place::Whole { node, .. } => node.mission == self.id,
        }
    }

    /// Finds the Local of a field of a node.
    ///
    /// # Arguments
    ///
    /// * `node`  - The node's place.
    /// * `field` - The field's Local's number.
    ///
    /// # Returns
    ///
    /// The Local, or `None` if the node holds no such value. It doesn't
    /// allocate.
    fn field_of(&self, node: usize, field: i64) -> Option<&Local> {
        let recs = self.plan.recs();
        let mut found = None;
        // The node's items, then its bases', without gathering them.
        let mut n = Some(self.nodes[node].node);
        while let Some(m) = n {
            let m = m.get(recs);
            interp::each_value(
                &m.items,
                &mut |l| {
                    if found.is_none() && l.get(recs).id == field {
                        found = Some(*l);
                    }
                },
                recs,
            );
            n = m.base;
        }
        found.map(|l| l.get(recs))
    }

    /// Writes the name of a place: its slot's path, or for a value with
    /// no slot, its path as a slot of it would have.
    ///
    /// # Arguments
    ///
    /// * `place` - The place.
    /// * `f`     - Where the name goes.
    ///
    /// # Errors
    ///
    /// What writing to `f` gives.
    fn write_place(
        &self,
        place: &Place,
        f: &mut dyn fmt::Write,
    ) -> fmt::Result {
        let (node, field, copy, at) = match place {
            Place::Slot(s) => return f.write_str(self.path_of_slot(*s)),
            Place::Whole {
                node,
                field,
                copy,
                at,
            } => (node, *field, *copy, *at),
        };
        f.write_str(self.path_of_node(*node))?;
        let Some(l) = self.field_of(node.index, field) else {
            return f.write_str("#?");
        };
        write!(f, "#{}", l.name)?;
        let vt = l.vt();
        let vt = match (copy, &vt.enc) {
            (Some(i), Encoding::Array(e)) => {
                write!(f, "[{i}]")?;
                &e.elem
            }
            _ => vt,
        };
        write_scalar_path(vt, at, f)
    }

    /// Finds the scalar of a slot where decoding put it, in a scratch's
    /// workspace, as a decoding that failed leaves it.
    ///
    /// # Arguments
    ///
    /// * `slot`    - The slot's place.
    /// * `scratch` - The scratch.
    ///
    /// # Returns
    ///
    /// The scalar, or `None` if no field decoded holds it.
    fn decoded_at<'s>(
        &self,
        slot: usize,
        scratch: &'s Scratch,
    ) -> Option<&'s Val> {
        let recs = self.plan.recs();
        self.nodes.iter().find_map(|n| {
            n.node.get(recs).fields.iter().find_map(|(_, l)| {
                let l = l.get(recs);
                let v = match self.field_run(l)? {
                    Run::Slots(first, count) => {
                        if !(first..first + count).contains(&slot) {
                            return None;
                        }
                        let v = scratch.work.vals.val(l.id)?;
                        return nth_scalar(v, l.vt(), slot - first, false);
                    }
                    Run::View(v) => v,
                };
                // An element of an entry that holds part of its argument.
                let (p, &first) = v
                    .elems
                    .iter()
                    .enumerate()
                    .find(|(_, &f)| (f..f + v.each).contains(&slot))?;
                let (Encoding::Array(e), Some(Val::Arr(xs, used))) =
                    (&l.vt().enc, scratch.work.vals.val(l.id))
                else {
                    return None;
                };
                nth_scalar(xs[..*used].get(p)?, &e.elem, slot - first, false)
            })
        })
    }

    /// Finds the bytes of a string or binary value an error is about.
    ///
    /// # Arguments
    ///
    /// * `place` - Where it is.
    /// * `from`  - The store or scratch that holds it.
    ///
    /// # Returns
    ///
    /// Its bytes, or `None` if it isn't there or isn't text.
    fn text_at<'s>(&self, place: &Place, from: Source<'s>) -> Option<&'s [u8]> {
        let v = match (place, from) {
            (Place::Slot(s), Source::Store(st)) => {
                st.values.val(s.index as i64)
            }
            (Place::Slot(s), Source::Scratch(sc)) => {
                match sc.values.val(s.index as i64) {
                    Some(v) => Some(v),
                    // Not kept, as unpacking failed: where decoding put
                    // it.
                    None => self.decoded_at(s.index, sc),
                }
            }
            (
                Place::Whole {
                    node,
                    field,
                    copy,
                    at,
                },
                from,
            ) => {
                let l = self.field_of(node.index, *field)?;
                let whole = match from {
                    Source::Store(st) => {
                        st.wholes.val(self.whole_of(l)? as i64)
                    }
                    Source::Scratch(sc) => sc.work.vals.val(*field),
                }?;
                let vt = l.vt();
                let (v, vt) = match (copy, whole, &vt.enc) {
                    (Some(i), Val::Arr(es, _), Encoding::Array(e)) => {
                        (es.get(*i)?, e.elem.clone())
                    }
                    _ => (whole, vt.clone()),
                };
                nth_scalar(v, &vt, *at, true)
            }
        }?;
        match v {
            Val::Str(t) => Some(t.as_bytes()),
            Val::Bytes(b) => Some(b),
            _ => None,
        }
    }

    /// Says why the codec can't run a node's packets, as the
    /// `RunError::Unsupported` that packing or unpacking it gives says.
    ///
    /// # Arguments
    ///
    /// * `node`    - The container or meta-command.
    /// * `packing` - Whether it is to be packed, rather than unpacked or
    ///               measured.
    ///
    /// # Returns
    ///
    /// Why, or `None` if the codec runs it, or it is another mission's.
    pub fn why_unsupported(
        &self,
        node: NodeId,
        packing: bool,
    ) -> Option<Unsupported<'_>> {
        if node.mission != self.id {
            return None;
        }
        let n = &self.nodes[node.index].node;
        let rec = n.get(self.plan.recs());
        if rec.abstract_ && packing {
            return Some(Unsupported::Abstract(&rec.key));
        }
        self.unsupported_reason(node, packing)
            .map(|w| Unsupported::Uses(self.plan.name(w)))
    }

    /// Gives the number of the reason the codec can't run a node's
    /// packets, as [`Mission::why_unsupported`] says it.
    ///
    /// # Arguments
    ///
    /// * `node`    - The container or meta-command, which must be this
    ///               mission's.
    /// * `packing` - Whether it is to be packed, rather than unpacked or
    ///               measured.
    ///
    /// # Returns
    ///
    /// The number, as [`Mission::reason`] takes it, or `None` if the
    /// codec runs it.
    fn unsupported_reason(&self, node: NodeId, packing: bool) -> Option<u32> {
        let n = &self.nodes[node.index].node;
        if n.get(self.plan.recs()).abstract_ {
            if packing {
                return self.plan.abstract_reason(n);
            }
            return self.plan.unsupported_from(n);
        }
        self.plan.unsupported(n)
    }

    /// Gives the text of the reason a [`RunError::Unsupported`] gives the
    /// number of, naming any setting in the Rust library's terms. It
    /// doesn't allocate: the text is written where it is shown.
    ///
    /// # Arguments
    ///
    /// * `reason` - The number.
    ///
    /// # Returns
    ///
    /// The text, to show with `Display`; `?` for a number this mission
    /// didn't give.
    pub fn reason(&self, reason: u32) -> ReasonText<'_> {
        self.reason_as(reason, Spelling::Library)
    }

    /// Gives the text of a reason, as [`Mission::reason`] does, naming
    /// any setting the way the caller's front end writes it.
    ///
    /// # Arguments
    ///
    /// * `reason`   - The number.
    /// * `spelling` - The front end's terms.
    ///
    /// # Returns
    ///
    /// The text, to show with `Display`.
    pub fn reason_as(&self, reason: u32, spelling: Spelling) -> ReasonText<'_> {
        ReasonText {
            text: self.plan.name(reason),
            spelling,
        }
    }
}

/// The text of a reason a [`RunError::Unsupported`] gives the number of,
/// as [`Mission::reason_as`] gives it. It holds the mission's own text,
/// which marks each setting it names, and writes it with each setting in
/// the front end's terms as it is shown, so that making it, showing it
/// into a buffer, or measuring it never allocates: turn it into a
/// `String` with `to_string` only where one is wanted.
///
/// It is `Send` and `Sync`: it borrows the mission's text, and holds no
/// state that changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReasonText<'m> {
    /// The mission's text, with a mark where it names a setting; the
    /// mission keeps it.
    text: &'m str,
    /// The terms each setting is named in when the text is written.
    spelling: Spelling,
}

impl fmt::Display for ReasonText<'_> {
    /// Writes the reason with each setting it names in the spelling.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        crate::setting::write(self.text, self.spelling, f)
    }
}

/// Why the codec can't run a node's packets, as
/// [`Mission::why_unsupported`] gives it, borrowed from the mission.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Unsupported<'m> {
    /// What the node or one it builds on uses that the codec doesn't run.
    Uses(&'m str),
    /// The node, named by its key, is abstract, which no packet is under
    /// `--resolve-open abstract-packet:reject`.
    Abstract(&'m str),
}

impl Unsupported<'_> {
    /// Writes the reason, naming any setting the way the caller's front
    /// end writes it.
    ///
    /// # Arguments
    ///
    /// * `spelling` - The front end's terms.
    /// * `f`        - Where the text goes.
    ///
    /// # Errors
    ///
    /// What writing to `f` gives.
    pub fn write_as(
        &self,
        spelling: Spelling,
        f: &mut dyn fmt::Write,
    ) -> fmt::Result {
        match self {
            Unsupported::Uses(w) => f.write_str(w),
            Unsupported::Abstract(k) => f.write_str(&crate::setting::render(
                &crate::dynxtce::interp::abstract_refusal(k),
                spelling,
            )),
        }
    }
}

impl fmt::Display for Unsupported<'_> {
    /// Writes the reason in the library's terms.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_as(Spelling::Library, f)
    }
}

/// Gives the name of a type's kind without copying it.
///
/// # Arguments
///
/// * `kind` - The kind, as the model holds it.
///
/// # Returns
///
/// The same name, or `another kind` for one this runtime doesn't fill.
pub(crate) fn kind_name(kind: &str) -> &'static str {
    let (other, kinds) = SetError::WANTS.split_last().expect("kinds");
    kinds.iter().find(|k| **k == kind).copied().unwrap_or(other)
}

/// Gives the name of the kind of value a slot of a type takes: its kind's,
/// but `string` for a boolean under `--resolve-open boolean-value:string`
/// (ambiguous 22), which takes the text of its oneStringValue or
/// zeroStringValue.
///
/// # Arguments
///
/// * `vt` - The type.
///
/// # Returns
///
/// The name, as [`kind_name`] gives it.
pub(crate) fn value_kind_name(vt: &VType) -> &'static str {
    if vt.bool_text {
        "string"
    } else {
        kind_name(&vt.kind)
    }
}

/// Why a value can't be given to a slot.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum SetError {
    /// The value is of another kind than the slot's type.
    Kind {
        /// The slot's kind, such as `int` or `string`.
        want: &'static str,
    },
    /// The value is outside the type's valid ranges, isn't one of an
    /// enumeration's values, is longer than the slot holds, has fewer or
    /// more characters than the type allows, or doesn't match the type's
    /// restrictionPattern.
    OutOfRange,
    /// The slot is another mission's.
    Foreign,
    /// A value of a type was given the wrong number of scalars.
    Count {
        /// How many the type has.
        want: usize,
    },
    /// The bytes given are too few for the value encoded.
    Short {
        /// How many it needs.
        need: usize,
    },
    /// The runtime couldn't encode the value, and why.
    Encode(PacketError),
    /// An integer is outside the values its slot holds: a calibrated
    /// integer type's, or one held as text's, by the type's own
    /// `sizeInBits` and `signed`, or an uncalibrated integer type's by its
    /// IntegerDataEncoding. Such a value would be encoded as a raw value
    /// that decodes to another value, or refused only when packed.
    Range {
        /// The value given.
        given: WideInt,
        /// The type's `sizeInBits`, or the encoding's.
        bits: u32,
        /// What limits the value.
        of: RangeOf,
    },
    /// The packet committed holds more than one value of a parameter,
    /// and under `--resolve-open instance-zero:reject`, the default,
    /// which of them is the parameter's current value is refused
    /// (contradictory 28; the user, 2026-12-27): `instance-zero:last`
    /// keeps the last, `first-in-packet` the first.
    HeldTwice {
        /// The parameter's first slot.
        slot: SlotId,
    },
}

/// What limits the values a [`SetError::Range`] is about, in the order
/// the C bridge numbers them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum RangeOf {
    /// A calibrated integer type, or one held as text, with
    /// `signed="false"`.
    UnsignedType,
    /// Such a type with `signed="true"`, XTCE's default.
    SignedType,
    /// An `unsigned` IntegerDataEncoding.
    Unsigned,
    /// A `twosComplement` IntegerDataEncoding.
    TwosComplement,
    /// A `signMagnitude` IntegerDataEncoding.
    SignMagnitude,
    /// A `onesComplement` IntegerDataEncoding.
    OnesComplement,
    /// A `BCD` IntegerDataEncoding: a decimal digit in each byte, and one
    /// in a leading 4 bits.
    Bcd,
    /// A `packedBCD` IntegerDataEncoding: a decimal digit in each 4 bits.
    PackedBcd,
}

impl RangeOf {
    /// Every kind, in the order the C bridge numbers them.
    pub const ALL: [RangeOf; 8] = [
        RangeOf::UnsignedType,
        RangeOf::SignedType,
        RangeOf::Unsigned,
        RangeOf::TwosComplement,
        RangeOf::SignMagnitude,
        RangeOf::OnesComplement,
        RangeOf::Bcd,
        RangeOf::PackedBcd,
    ];

    /// Gives the values a slot of this kind and size holds.
    ///
    /// # Arguments
    ///
    /// * `bits` - The type's or encoding's size in bits, 1 to 128.
    ///
    /// # Returns
    ///
    /// The smallest value, 0 or less, and the largest, 0 or more.
    pub fn limits(self, bits: u32) -> (i128, u128) {
        let bits = bits.clamp(1, 128);
        // 2^(bits - 1) - 1: the largest value of a signed encoding.
        let half = u128::MAX.checked_shr(129 - bits).unwrap_or(0);
        let digits = match self {
            RangeOf::Bcd => bits / 8 + u32::from(bits % 8 == 4),
            RangeOf::PackedBcd => bits / 4,
            _ => 0,
        };
        match self {
            RangeOf::UnsignedType | RangeOf::Unsigned => {
                (0, u128::MAX >> (128 - bits))
            }
            RangeOf::SignedType | RangeOf::TwosComplement => {
                (-(half as i128) - 1, half)
            }
            RangeOf::SignMagnitude | RangeOf::OnesComplement => {
                (-(half as i128), half)
            }
            RangeOf::Bcd | RangeOf::PackedBcd => {
                (0, 10u128.saturating_pow(digits) - 1)
            }
        }
    }

    /// Says whether the limit is the type's own, not its encoding's.
    ///
    /// # Returns
    ///
    /// True for a calibrated integer type or one held as text.
    pub fn of_type(self) -> bool {
        matches!(self, RangeOf::UnsignedType | RangeOf::SignedType)
    }

    /// Gives the limit's kind of a slot's type.
    ///
    /// # Arguments
    ///
    /// * `vt` - The slot's type.
    ///
    /// # Returns
    ///
    /// The kind and the bits; `None` for a type whose integers no such
    /// limit holds, such as one with a float encoding. An enumeration's
    /// is its IntegerDataEncoding's.
    fn of(vt: &VType) -> Option<(RangeOf, u32)> {
        match vt.kind.as_str() {
            "int" => {
                if let Some(own) = RangeOf::of_own(vt) {
                    return Some(own);
                }
            }
            // An enumeration's value is held as its encoding holds it,
            // whether or not a label lists it.
            "enum" => {}
            _ => return None,
        }
        RangeOf::of_encoding(vt)
    }

    /// Gives the limit's kind of a type's IntegerDataEncoding.
    ///
    /// # Arguments
    ///
    /// * `vt` - The type.
    ///
    /// # Returns
    ///
    /// The kind and the bits; `None` for a type with another encoding.
    fn of_encoding(vt: &VType) -> Option<(RangeOf, u32)> {
        let (of, bits) = match &vt.enc {
            Encoding::Int(e) => (
                match e.encoding.as_str() {
                    "unsigned" => RangeOf::Unsigned,
                    "twosComplement" => RangeOf::TwosComplement,
                    "signMagnitude" => RangeOf::SignMagnitude,
                    "onesComplement" => RangeOf::OnesComplement,
                    "BCD" => RangeOf::Bcd,
                    "packedBCD" => RangeOf::PackedBcd,
                    _ => return None,
                },
                e.bits,
            ),
            _ => return None,
        };
        Some((of, u32::try_from(bits).ok()?))
    }

    /// Gives the limit's kind of a calibrated integer type, or one held as
    /// text, by its own `sizeInBits` and `signed`.
    ///
    /// # Arguments
    ///
    /// * `vt` - The type.
    ///
    /// # Returns
    ///
    /// The kind and the bits; `None` for any other type.
    fn of_own(vt: &VType) -> Option<(RangeOf, u32)> {
        let (bits, signed) = vt.eng?;
        let of = if signed {
            RangeOf::SignedType
        } else {
            RangeOf::UnsignedType
        };
        Some((of, u32::try_from(bits).ok()?))
    }

    /// Gives the values a calibrated integer type, or one held as text,
    /// holds by its own `sizeInBits` and `signed`: those a calibrated
    /// value is rounded into, which decoding and setting refuse a value
    /// outside of.
    ///
    /// # Arguments
    ///
    /// * `vt` - The type.
    ///
    /// # Returns
    ///
    /// The smallest value and the largest; `None` for any other type.
    pub fn own_limits(vt: &VType) -> Option<(i128, u128)> {
        let (of, bits) = RangeOf::of_own(vt)?;
        Some(of.limits(bits))
    }

    /// Gives the values an integer's generated field holds, by its width
    /// (8, 16, 32, 64 or 128) and signedness.
    ///
    /// # Arguments
    ///
    /// * `vt` - The integer's type.
    ///
    /// # Returns
    ///
    /// The smallest value and the largest.
    pub fn field_limits(vt: &VType) -> (i128, u128) {
        let of = if vt.signed() {
            RangeOf::SignedType
        } else {
            RangeOf::UnsignedType
        };
        of.limits(u32::try_from(vt.width()).unwrap_or(128))
    }

    /// Gives the words that name the limit, as XTCE writes it.
    ///
    /// # Returns
    ///
    /// The name: the type's `signed`, or the encoding's `encoding`.
    fn xtce(self) -> &'static str {
        match self {
            RangeOf::UnsignedType => "signed=\"false\"",
            RangeOf::SignedType => "signed=\"true\"",
            RangeOf::Unsigned => "encoding=\"unsigned\"",
            RangeOf::TwosComplement => "encoding=\"twosComplement\"",
            RangeOf::SignMagnitude => "encoding=\"signMagnitude\"",
            RangeOf::OnesComplement => "encoding=\"onesComplement\"",
            RangeOf::Bcd => "encoding=\"BCD\"",
            RangeOf::PackedBcd => "encoding=\"packedBCD\"",
        }
    }
}

impl SetError {
    /// Every kind a `Kind` error says a slot holds: the kinds of type the
    /// runtime fills, then the one for any other.
    pub const WANTS: [&'static str; 9] = [
        "int",
        "float",
        "enum",
        "bool",
        "string",
        "binary",
        "array",
        "aggregate",
        "another kind",
    ];

    /// What a [`SetError::HeldTwice`] says, which the bridges put after
    /// the parameter's path.
    pub const HELD_TWICE: &'static str =
        "the packet holds more than one value of the parameter, and which \
         of them the store keeps is refused, as XTCE's schema makes \
         instance 0 the first in a packet and its Element Description the \
         last decoded (contradictory 28): give --resolve-open \
         instance-zero:last to keep the last, or \
         instance-zero:first-in-packet to keep the first";
}

impl fmt::Display for SetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SetError::Kind { want } => {
                write!(f, "the slot holds {want} values")
            }
            SetError::OutOfRange => f.write_str(
                "the value is out of range, has a number of characters \
                 its type doesn't allow, or doesn't match its type's \
                 restrictionPattern",
            ),
            SetError::Foreign => f.write_str("a slot of another mission"),
            SetError::Count { want } => {
                write!(f, "the type has {want} values")
            }
            SetError::Short { need } => {
                write!(f, "the value needs {need} bytes")
            }
            SetError::Encode(e) => write!(f, "can't encode the value: {e}"),
            SetError::Range { given, bits, of } => {
                write_range(f, given, *bits, *of)
            }
            SetError::HeldTwice { .. } => f.write_str(SetError::HELD_TWICE),
        }
    }
}

/// Writes what a [`SetError::Range`] says: the value given, the values
/// its slot holds, and why.
///
/// # Arguments
///
/// * `f`     - Where the text goes.
/// * `given` - The value given.
/// * `bits`  - The type's or encoding's size in bits.
/// * `of`    - What limits the value.
///
/// # Returns
///
/// Ok.
///
/// # Errors
///
/// What writing to `f` gives.
fn write_range(
    f: &mut dyn fmt::Write,
    given: &WideInt,
    bits: u32,
    of: RangeOf,
) -> fmt::Result {
    use crate::dynxtce::wide;
    match (wide::to_i128(given), wide::to_u128(given)) {
        (Some(v), _) => write!(f, "{v}")?,
        (None, Some(u)) => write!(f, "{u}")?,
        (None, None) => write!(f, "{}", wide::to_big(given))?,
    }
    let negative = given < &wide::from_i128(0);
    let (lo, hi) = of.limits(bits);
    let (whose, what) = if of.of_type() {
        ("type", "the type in the XTCE document")
    } else {
        ("encoding", "the IntegerDataEncoding in the XTCE document")
    };
    if negative && lo == 0 && of.of_type() {
        f.write_str(" is negative, but its type is unsigned")?;
    } else if negative && lo == 0 {
        f.write_str(" is negative, but its encoding holds no negative values")?;
    } else if negative {
        write!(f, " is less than its {whose} holds")?;
    } else {
        write!(f, " is more than its {whose} holds")?;
    }
    if of.of_type() {
        let sign = if lo == 0 { "an unsigned" } else { "a signed" };
        write!(f, ": {sign} {bits}-bit integer")?;
    } else {
        write!(f, ": its IntegerDataEncoding")?;
    }
    write!(
        f,
        " (sizeInBits=\"{bits}\" {}) holds {lo} to {hi}. Give a value in \
         that range, or widen {what}",
        of.xtce()
    )
}

/// Checks an integer given for a slot against the values the slot holds:
/// a calibrated integer type's, or one held as text's, by the type's own
/// `sizeInBits` and `signed`, or an uncalibrated integer type's, an
/// enumeration's or a raw value's by its IntegerDataEncoding.
///
/// # Arguments
///
/// * `vt`    - The slot's type.
/// * `value` - The value given.
///
/// # Errors
///
/// Range, if the slot doesn't hold the value.
fn check_size(vt: &VType, value: Datum<'_>) -> Result<(), SetError> {
    use crate::dynxtce::wide;
    let Some((of, bits)) = RangeOf::of(vt) else {
        return Ok(());
    };
    let given = match value {
        Datum::Int(i) | Datum::Enum(i) => wide::from_i128(i),
        Datum::UInt(u) => wide::from_u128(u),
        Datum::Big(b) => *b,
        _ => return Ok(()),
    };
    let (lo, hi) = of.limits(bits);
    let fits = match (wide::to_i128(&given), wide::to_u128(&given)) {
        (Some(v), _) if v < 0 => v >= lo,
        (Some(v), _) => v as u128 <= hi,
        (None, Some(u)) => u <= hi,
        (None, None) => false,
    };
    if fits {
        Ok(())
    } else {
        Err(SetError::Range { given, bits, of })
    }
}

impl std::error::Error for SetError {}

/// The current value of every slot of a mission, as a ground system's
/// table of current values holds them.
#[derive(Debug)]
pub struct Store {
    /// The number of the mission it belongs to.
    pub(super) mission: u64,
    /// Each slot's type.
    pub(super) types: Arc<Vec<Arc<VType>>>,
    /// Each slot's raw type.
    raw_types: Arc<Vec<Arc<VType>>>,
    /// The most bytes each string or binary slot holds.
    pub(super) caps: Arc<Vec<usize>>,
    /// Each slot's value.
    pub(super) values: Values,
    /// Each slot's raw value, where unpacking or `set_raw` gave one.
    pub(super) raws: Values,
    /// Whether each slot's raw value is to be packed as it is, because
    /// `set_raw` gave it.
    raw_set: Vec<bool>,
    /// Whether the program gave each slot its value, through `set` or
    /// `set_raw`, rather than unpacking or an initialValue: a value the
    /// packet works out, such as a count, is checked against what it
    /// works out only then.
    program_set: Vec<bool>,
    /// Whether each slot holds the initialValue a new store gives it,
    /// nothing having set, unpacked or cleared it since.
    pub(super) from_initial: Vec<bool>,
    /// The storage packing reuses, locked for the length of one packing so
    /// that a store shared between threads packs from one at a time.
    work: Mutex<Workspace>,
    /// Room for a wide integer, made with the store, in which a value
    /// given for a slot of a type of more than 64 bits is checked before
    /// the slot changes, so that checking it allocates nothing; locked
    /// for the length of one check, so that a store shared between
    /// threads checks one at a time.
    scratch: Mutex<Val>,
    /// The whole value of each field that has no slots, by its place in
    /// the mission's list of them.
    wholes: Values,
    /// Which values setting a slot accepts, as the mission's
    /// `--resolve-open` chose, and whether a raw value's valid ranges
    /// are checked, as [`Store::skip_raw_range_check`] set it.
    rules: interp::Rules,
}

/// A packet decoded and not yet committed: the values of the slots it
/// sets.
#[derive(Debug)]
pub struct Scratch {
    /// The number of the mission it belongs to.
    pub(super) mission: u64,
    /// The storage decoding reuses.
    work: Workspace,
    /// The value of each slot the packet sets.
    values: Values,
    /// The raw value of each such slot.
    raws: Values,
    /// The slots the packet sets, in order.
    pub(super) touched: Vec<usize>,
    /// What [`Mission::judge`] found of the validity of each slot's
    /// value, by the slot's place: `Unjudged` for every slot until it is
    /// called after an unpacking, which a current value table's commit
    /// records.
    pub(super) judged: Vec<Validity>,
    /// The place among the mission's nodes of the container or
    /// meta-command of the packet last unpacked, or `None` if the last
    /// failed: a number, so that unpacking changes no reference count
    /// that other threads share.
    pub(super) last: Option<usize>,
    /// The whole value of each field that has no slots.
    wholes: Values,
    /// The whole values the packet sets.
    touched_wholes: Vec<usize>,
    /// Under `--resolve-open instance-zero:last`, the value of the first
    /// copy of each parameter that conditions read from the current value
    /// table and that the packet holds more than once, by slot, which a
    /// table's commit records in the slot's ring of earlier values before
    /// the last copy, which a [`Store`] keeps.
    copies: Values,
    /// The raw values of those copies.
    copies_raw: Values,
    /// The slots `copies` sets, each with how many copies of its value
    /// the packet holds beyond the first, which a table's commit counts
    /// in the slot's sequence.
    pub(super) copied: Vec<(usize, u64)>,
    /// The first slot of a parameter the packet holds more than one
    /// value of, under `--resolve-open instance-zero:reject`, which
    /// committing then refuses; `None` for none.
    pub(super) twice: Option<usize>,
    /// Room for a CustomAlgorithm's outputs, as many as the mission's
    /// largest gives, made with the scratch so that evaluating them
    /// allocates nothing; locked while one is evaluated, as
    /// [`Mission::derived`] is given the scratch shared.
    outputs: Mutex<Vec<f64>>,
}

/// Gives the number of slots a value of a type has.
///
/// # Arguments
///
/// * `vt` - The type.
///
/// # Returns
///
/// One for a scalar, and the sum of its members' or elements' for an
/// aggregate or array; a member a repeated container's copy is fixed
/// at has none.
fn slot_count(vt: &VType) -> usize {
    scalar_count(vt, false)
}

/// Tells whether a value of a type must have one of its slots set to be
/// whole: not an element of an array whose count another value gives,
/// which may have fewer elements than it has slots, nor of a member a
/// repeated container's copy may lack.
///
/// # Arguments
///
/// * `vt` - The type.
/// * `i`  - The slot's index among the value's, as [`slot_count`] counts
///          them.
///
/// # Returns
///
/// Whether the slot must be set.
fn slot_required(vt: &VType, i: usize) -> bool {
    match &vt.enc {
        Encoding::Aggregate(e) => {
            let mut i = i;
            for m in e.members.iter().filter(|m| m.fixed.is_none()) {
                let n = slot_count(&m.vtype);
                if i < n {
                    return !m.optional && slot_required(&m.vtype, i);
                }
                i -= n;
            }
            true
        }
        Encoding::Array(e) => {
            if e.shape.is_empty() && matches!(e.count, Count::Dyn(_)) {
                return false;
            }
            slot_required(&e.elem, i % slot_count(&e.elem).max(1))
        }
        _ => true,
    }
}

/// Gives the number of scalars a value of a type has.
///
/// # Arguments
///
/// * `vt`  - The type.
/// * `all` - Whether to count the members a repeated container's copy
///           is fixed at, which have no slots.
///
/// # Returns
///
/// One for a scalar, and the sum of its members' or elements' for an
/// aggregate or array.
fn scalar_count(vt: &VType, all: bool) -> usize {
    match &vt.enc {
        Encoding::Aggregate(e) => e
            .members
            .iter()
            .filter(|m| all || m.fixed.is_none())
            .map(|m| scalar_count(&m.vtype, all))
            .sum(),
        Encoding::Array(e) => array_len(e) * scalar_count(&e.elem, all),
        _ => 1,
    }
}

/// Writes the rest of the path of a scalar of a value, as [`expand`]
/// names it, counting the members a repeated container's copy is fixed at
/// too, without allocating.
///
/// # Arguments
///
/// * `vt` - The value's type.
/// * `at` - The scalar's place among the value's.
/// * `f`  - Where the path goes.
///
/// # Returns
///
/// Ok.
///
/// # Errors
///
/// What writing to `f` gives.
///
/// [`expand`]: super::expand
fn write_scalar_path(
    vt: &VType,
    mut at: usize,
    f: &mut dyn fmt::Write,
) -> fmt::Result {
    match &vt.enc {
        Encoding::Aggregate(e) => {
            for m in &e.members {
                let n = scalar_count(&m.vtype, true);
                if at < n {
                    for (c, k) in &m.copy {
                        write!(f, ".{c}[{k}]")?;
                    }
                    write!(f, ".{}", m.name)?;
                    return write_scalar_path(&m.vtype, at, f);
                }
                at -= n;
            }
            Ok(())
        }
        Encoding::Array(e) => {
            let each = scalar_count(&e.elem, true);
            if each == 0 {
                return Ok(());
            }
            let i = at / each;
            for k in e.doc_dims() {
                write!(f, "[{}]", e.xtce_index(i, k))?;
            }
            write_scalar_path(&e.elem, at % each, f)
        }
        _ => Ok(()),
    }
}

/// Gives the most elements an array holds.
///
/// # Arguments
///
/// * `e` - The array's encoding.
///
/// # Returns
///
/// The product of its dimensions' sizes, or the most its count allows.
fn array_len(e: &crate::model::ArrayEnc) -> usize {
    e.max_count().max(0) as usize
}

/// Gives the criteria among some that compare a value with a constant by
/// `==`, as an argument assignment does.
///
/// # Arguments
///
/// * `terms` - The criteria, ANDed.
/// * `recs`  - The records of the model.
///
/// # Returns
///
/// Each one's value, the path to the scalar it compares, and the
/// constant.
fn constants<'r>(
    terms: &[crate::model::Term],
    recs: &'r crate::model::Records,
) -> Vec<(&'r Shared<Local>, &'r [crate::model::PathStep], &'r Lit)> {
    terms
        .iter()
        .filter_map(|t| match t {
            crate::model::Term::Criterion(c) => {
                let c = c.get(recs);
                match (&c.value, &c.other) {
                    (Some(v), None) if c.op == "==" && !c.raw && !c.picks() => {
                        Some((&c.local, c.path.as_slice(), v))
                    }
                    _ => None,
                }
            }
            _ => None,
        })
        .collect()
}

/// Gives the scalar at a place among a value's slots, as
/// [`slot_offset`] counts them, or among all its scalars.
///
/// # Arguments
///
/// * `v`   - The value.
/// * `vt`  - Its type.
/// * `at`  - The place.
/// * `all` - Whether the members a repeated container's copy is fixed
///           at, which have no slots, count.
///
/// # Returns
///
/// The scalar, or `None` if it isn't there.
fn nth_scalar<'v>(
    v: &'v Val,
    vt: &VType,
    at: usize,
    all: bool,
) -> Option<&'v Val> {
    match (&vt.enc, v) {
        (Encoding::Aggregate(e), Val::Agg(ms)) => {
            let mut at = at;
            for (m, x) in e.members.iter().zip(ms) {
                if !all && m.fixed.is_some() {
                    continue;
                }
                let n = scalar_count(&m.vtype, all);
                if at < n {
                    return nth_scalar(x.held()?, &m.vtype, at, all);
                }
                at -= n;
            }
            None
        }
        (Encoding::Array(e), Val::Arr(es, _)) => {
            let n = scalar_count(&e.elem, all).max(1);
            nth_scalar(es.get(at / n)?, &e.elem, at % n, all)
        }
        _ => (at == 0).then_some(v),
    }
}

/// Gives the place, among a value's slots, of the scalar a path reaches.
///
/// # Arguments
///
/// * `vt`   - The value's type.
/// * `path` - The member and index steps to the scalar.
///
/// # Returns
///
/// The place, or `None` for a step into an array whose count varies in
/// another dimension, or to a member a repeated container's copy is
/// fixed at, which has no slot.
pub(crate) fn slot_offset(
    vt: &VType,
    path: &[crate::model::PathStep],
) -> Option<usize> {
    scalar_offset(vt, path, false)
}

/// Gives the place, among a value's slots or all its scalars, of the
/// scalar a path reaches.
///
/// # Arguments
///
/// * `vt`   - The value's type.
/// * `path` - The member and index steps to the scalar.
/// * `all`  - Whether the members a repeated container's copy is fixed
///            at, which have no slots, count.
///
/// # Returns
///
/// The place, or `None` for a step into an array whose count varies in
/// another dimension, or, unless `all`, to a fixed member.
pub(crate) fn scalar_offset(
    vt: &VType,
    path: &[crate::model::PathStep],
    all: bool,
) -> Option<usize> {
    let mut at = 0;
    let mut vt = vt;
    for s in path {
        match (s, &vt.enc) {
            (crate::model::PathStep::Field(ident), Encoding::Aggregate(e)) => {
                let i = e.members.iter().position(|m| &m.ident == ident)?;
                if !all && e.members[i].fixed.is_some() {
                    return None;
                }
                at += member_offset(e, i, all);
                vt = &e.members[i].vtype;
            }
            (crate::model::PathStep::Index(ix), Encoding::Array(e))
                if ix.stride == 0 =>
            {
                at += ix.i as usize * scalar_count(&e.elem, all);
                vt = &e.elem;
            }
            _ => return None,
        }
    }
    Some(at)
}

/// Gives the place of a member's first scalar among an aggregate's slots
/// or all its scalars.
///
/// # Arguments
///
/// * `e`   - The aggregate's encoding.
/// * `i`   - The member's place among its members.
/// * `all` - Whether the members a repeated container's copy is fixed
///           at, which have no slots, count.
///
/// # Returns
///
/// The place.
pub(crate) fn member_offset(
    e: &crate::model::AggregateEnc,
    i: usize,
    all: bool,
) -> usize {
    e.members[..i]
        .iter()
        .filter(|m| all || m.fixed.is_none())
        .map(|m| scalar_count(&m.vtype, all))
        .sum()
}

/// Describes the shape of a value's storage: its kinds, members,
/// elements and room.
///
/// # Arguments
///
/// * `v` - The storage.
///
/// # Returns
///
/// The description, the same for storage of the same shape.
fn shape(v: &Val) -> String {
    match v {
        Val::Agg(ms) => {
            let inner: Vec<String> = ms.iter().map(shape).collect();
            format!("{{{}}}", inner.join(","))
        }
        Val::Arr(es, _) => {
            let inner: Vec<String> = es.iter().map(shape).collect();
            format!("[{}]", inner.join(","))
        }
        Val::Str(s) => format!("s{}", s.capacity()),
        Val::Bytes(b) => format!("b{}", b.capacity()),
        Val::Big(_) => "w".into(),
        Val::Maybe(b, _) => format!("?{}", shape(b)),
        x => format!("{:?}", std::mem::discriminant(x)),
    }
}

/// Spreads a value of a packet over its slots.
///
/// # Arguments
///
/// * `vt`    - Its type.
/// * `v`     - The value, or `None` where it is absent.
/// * `slots` - The slots' storage.
/// * `at`    - The next slot to fill; it is moved past the value's.
fn scatter(vt: &VType, v: Option<&Val>, slots: &mut Values, at: &mut usize) {
    match (&vt.enc, v) {
        (Encoding::Aggregate(e), Some(Val::Agg(ms))) => {
            for (m, x) in e.members.iter().zip(ms) {
                if m.fixed.is_none() {
                    // A member a copy lacks leaves its slots absent.
                    scatter(&m.vtype, x.held(), slots, at);
                }
            }
        }
        (Encoding::Array(e), Some(Val::Arr(xs, used))) if e.varies_inside() => {
            // Each element in the slot it has in the largest array: all
            // absent first, then those there.
            let (base, each) = (*at, slot_count(&e.elem));
            for _ in 0..array_len(e) {
                scatter(&e.elem, None, slots, at);
            }
            let n = *used as i64 / others(e);
            for (i, x) in xs[..*used].iter().enumerate() {
                let mut k = base + e.max_place(i, n) * each;
                scatter(&e.elem, Some(x), slots, &mut k);
            }
        }
        (Encoding::Array(e), Some(Val::Arr(xs, used))) => {
            let held = xs[..*used].iter().map(Some);
            for x in held.chain(std::iter::repeat(None)).take(array_len(e)) {
                scatter(&e.elem, x, slots, at);
            }
        }
        (Encoding::Aggregate(_) | Encoding::Array(_), _) => {
            for _ in 0..slot_count(vt) {
                slots.absent(*at as i64);
                *at += 1;
            }
        }
        (_, Some(x)) => {
            let mut s = slots.take(*at as i64);
            assign(&mut s, x);
            slots.put(*at as i64, s);
            *at += 1;
        }
        (_, None) => {
            slots.absent(*at as i64);
            *at += 1;
        }
    }
}

/// Gives how many elements of an array one index of the dimension
/// another value gives stands for: the product of the other dimensions'
/// sizes.
///
/// # Arguments
///
/// * `e` - The array's encoding.
///
/// # Returns
///
/// The number, 1 for an array whose size is fixed.
fn others(e: &crate::model::ArrayEnc) -> i64 {
    match &e.count {
        Count::Dyn(d) => d.factor.max(1),
        Count::Int(_) => 1,
    }
}

/// What building a value from its slots found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Gathered {
    /// Every slot it needs has a value.
    Whole,
    /// A slot it needs has none.
    Missing,
    /// The elements set of an array whose size varies inside another
    /// dimension are of no shape it can have: some row is longer than
    /// another.
    BadShape,
}

impl Gathered {
    /// Combines what two parts of one value found: the worse.
    ///
    /// # Arguments
    ///
    /// * `o` - What the other part found.
    ///
    /// # Returns
    ///
    /// What the two found together.
    fn and(self, o: Gathered) -> Gathered {
        match (self, o) {
            (Gathered::BadShape, _) | (_, Gathered::BadShape) => {
                Gathered::BadShape
            }
            (Gathered::Missing, _) | (_, Gathered::Missing) => {
                Gathered::Missing
            }
            _ => Gathered::Whole,
        }
    }
}

/// Says whether any slot of a run has a value, engineering or raw.
///
/// # Arguments
///
/// * `store` - The current values.
/// * `first` - The first slot.
/// * `count` - How many slots.
///
/// # Returns
///
/// Whether one has.
fn any_set(store: &Store, first: usize, count: usize) -> bool {
    (first..first + count)
        .any(|i| store.raw_set[i] || store.values.val(i as i64).is_some())
}

/// Builds an array whose size varies in a dimension inside another from
/// its slots, in its storage: the size of that dimension is the most
/// any element set gives, and every element of the array that size
/// makes must be set.
///
/// # Arguments
///
/// * `e`     - The array's encoding.
/// * `es`    - Its elements' storage.
/// * `used`  - How many elements it has; set.
/// * `store` - The current values.
/// * `at`    - The array's first slot; it is moved past the array's.
///
/// # Returns
///
/// Whole, or BadShape if an element of the array that size makes isn't
/// set whole.
fn gather_inside(
    e: &crate::model::ArrayEnc,
    es: &mut [Val],
    used: &mut usize,
    store: &Store,
    at: &mut usize,
) -> Gathered {
    let (base, each, most) = (*at, slot_count(&e.elem), array_len(e));
    *at += most * each;
    let v = e.sizes.iter().position(Option::is_none).unwrap_or(0);
    let n = (0..most)
        .filter(|&p| any_set(store, base + p * each, each))
        .map(|p| e.index_at(p, v, e.max_varying()) + 1)
        .max()
        .unwrap_or(0);
    let count = (n * others(e)) as usize;
    *used = 0;
    for (i, x) in es.iter_mut().take(count).enumerate() {
        let mut k = base + e.max_place(i, n) * each;
        if gather(&e.elem, x, store, &mut k) != Gathered::Whole {
            return Gathered::BadShape;
        }
        *used += 1;
    }
    Gathered::Whole
}

/// A parameter that conditions read from the current value table and
/// that a packet holds, as [`Mission::find_held_twice`] gathers it: its
/// key; its first slot and how many it has, if it has slots of its own;
/// for each copy, in the packet's order, whether it can hold the slots
/// and whether it can be kept whole and copied into them; and the number
/// and type of the Local of each copy, in the same order.
type Held<'a> = (
    &'a str,
    Option<(usize, usize)>,
    Vec<(bool, bool)>,
    Vec<(i64, Arc<VType>)>,
);

/// A parameter that conditions read from the current value table and
/// that a packet holds more than once, under `--resolve-open
/// instance-zero:last`, whose first copy a table's commit records among
/// its earlier values before the last.
#[derive(Debug, Clone)]
pub(crate) struct LastCopies {
    /// The parameter's first slot.
    first: usize,
    /// How many slots it has.
    count: usize,
    /// The number and type of the Local of each copy, in the packet's
    /// order.
    copies: Vec<(i64, Arc<VType>)>,
}

/// Where a field's value is among the slots.
#[derive(Clone, Copy)]
enum Run<'m> {
    /// A run of slots: the first, and how many.
    Slots(usize, usize),
    /// The argument's slots of the elements of an array entry that holds
    /// part of its argument.
    View(&'m View),
}

impl Run<'_> {
    /// Gives the first slot the value reads.
    ///
    /// # Returns
    ///
    /// The slot; `usize::MAX`, as no slot, for a view with no elements.
    fn first(self) -> usize {
        match self {
            Run::Slots(first, _) => first,
            Run::View(v) => v.elems.first().copied().unwrap_or(usize::MAX),
        }
    }

    /// Tells whether a flag is set for any slot the value reads.
    ///
    /// # Arguments
    ///
    /// * `flags` - A flag for each slot, such as whether the program set
    ///             it.
    ///
    /// # Returns
    ///
    /// Whether one is.
    fn any(self, flags: &[bool]) -> bool {
        match self {
            Run::Slots(first, count) => {
                flags[first..first + count].iter().any(|&s| s)
            }
            Run::View(v) => v
                .elems
                .iter()
                .any(|&f| flags[f..f + v.each].iter().any(|&s| s)),
        }
    }
}

/// Builds the value of an array entry that holds part of its argument
/// from the argument's slots, in its storage.
///
/// # Arguments
///
/// * `vt`    - The entry's type, an array of a fixed size.
/// * `view`  - Where its elements are among the argument's slots.
/// * `dst`   - Its storage.
/// * `store` - The current values.
///
/// # Returns
///
/// Whole, if every slot it needs has a value; Missing, if one hasn't;
/// BadShape, if an element holds an array set in no shape its type
/// allows.
fn gather_view(
    vt: &VType,
    view: &View,
    dst: &mut Val,
    store: &Store,
) -> Gathered {
    let (Encoding::Array(e), Val::Arr(es, used)) = (&vt.enc, dst) else {
        unreachable!("an array")
    };
    let mut ok = Gathered::Whole;
    for (x, &first) in es.iter_mut().zip(&view.elems) {
        let mut at = first;
        ok = ok.and(gather(&e.elem, x, store, &mut at));
    }
    *used = view.elems.len();
    ok
}

/// Puts the value of an array entry that holds part of its argument into
/// the argument's slots of its elements, leaving the others as they are.
///
/// # Arguments
///
/// * `vt`    - The entry's type, an array of a fixed size.
/// * `v`     - The value; `None` makes the elements' slots absent.
/// * `view`  - Where its elements are among the argument's slots.
/// * `slots` - The slots.
fn scatter_view(vt: &VType, v: Option<&Val>, view: &View, slots: &mut Values) {
    let Encoding::Array(e) = &vt.enc else {
        unreachable!("an array")
    };
    let xs = match v {
        Some(Val::Arr(xs, used)) => &xs[..*used],
        _ => &[],
    };
    for (p, &first) in view.elems.iter().enumerate() {
        let mut at = first;
        scatter(&e.elem, xs.get(p), slots, &mut at);
    }
}

/// Builds a value of a packet from its slots, in its storage.
///
/// # Arguments
///
/// * `vt`    - Its type.
/// * `dst`   - Its storage.
/// * `store` - The current values.
/// * `at`    - The next slot to read; it is moved past the value's.
///
/// # Returns
///
/// Whole, if every slot it needs has a value; Missing, if one hasn't;
/// BadShape, if it holds an array set in no shape its type allows.
fn gather(
    vt: &VType,
    dst: &mut Val,
    store: &Store,
    at: &mut usize,
) -> Gathered {
    match &vt.enc {
        Encoding::Aggregate(e) => {
            let Val::Agg(ms) = dst else {
                unreachable!("an aggregate")
            };
            let mut ok = Gathered::Whole;
            for (m, x) in e.members.iter().zip(ms.iter_mut()) {
                match (&m.fixed, x) {
                    // What a copy is fixed at is written whatever is set.
                    (Some(f), x) => interp::lit_assign(x, &m.vtype, &f.value),
                    // A member a copy may lack, which it lacks when its
                    // slots aren't all set.
                    (None, Val::Maybe(b, p)) => {
                        let got = gather(&m.vtype, b, store, at);
                        *p = matches!(got, Gathered::Whole);
                        if let Gathered::Missing = got {
                            continue;
                        }
                        ok = ok.and(got);
                    }
                    (None, x) => ok = ok.and(gather(&m.vtype, x, store, at)),
                }
            }
            ok
        }
        Encoding::Array(e) if e.varies_inside() => {
            let Val::Arr(es, used) = dst else {
                unreachable!("an array")
            };
            gather_inside(e, es, used, store, at)
        }
        Encoding::Array(e) => {
            let Val::Arr(es, used) = dst else {
                unreachable!("an array")
            };
            let n = slot_count(&e.elem);
            // Copies that encoding writes one value into
            // (repeat-encode:same-value) hold the one the program sets.
            let fixed = matches!(e.count, Count::Int(_)) && !e.same;
            // The storage, made with the store, has room for every element
            // the array's count allows (see interp::template), so nothing
            // is made here.
            let most = array_len(e);
            debug_assert!(es.len() >= most, "storage made too small");
            let mut got = 0;
            let mut ended = false;
            for x in es.iter_mut().take(most) {
                if ended {
                    *at += n;
                    continue;
                }
                // An array whose count varies also ends at the first
                // element none of whose slots is set, which a member that
                // may be left out would otherwise make whole.
                if !fixed && !any_set(store, *at, n) {
                    ended = true;
                    *at += n;
                    continue;
                }
                let mut k = *at;
                match gather(&e.elem, x, store, &mut k) {
                    Gathered::Whole => got += 1,
                    // An array whose count varies ends at the first
                    // element without a value.
                    Gathered::Missing if !fixed => ended = true,
                    bad => {
                        *at += n * (most - got);
                        return bad;
                    }
                }
                *at += n;
            }
            *used = got;
            Gathered::Whole
        }
        _ => {
            let i = *at;
            *at += 1;
            if store.raw_set[i] {
                // A raw value set for a slot is packed as it is.
                match store.raws.val(i as i64) {
                    // Into the room setup made for a wide engineering
                    // value, if there is one.
                    Some(Val::Int(x)) => interp::put_raw_int(
                        dst,
                        crate::dynxtce::wide::from_i128(*x),
                    ),
                    Some(Val::Big(x)) => interp::put_raw_int(dst, **x),
                    Some(Val::Float(x)) => *dst = Val::RawFloat(*x),
                    Some(x) => assign(dst, x),
                    None => return Gathered::Missing,
                }
                return Gathered::Whole;
            }
            match store.values.val(i as i64) {
                Some(x) => {
                    if matches!(
                        dst,
                        Val::RawInt(_) | Val::RawU128(_) | Val::RawFloat(_)
                    ) {
                        *dst = Val::Bool(false);
                    }
                    assign(dst, x);
                    Gathered::Whole
                }
                None => Gathered::Missing,
            }
        }
    }
}

/// Converts a value to a datum.
///
/// # Arguments
///
/// * `v` - The value.
///
/// # Returns
///
/// The datum.
pub(crate) fn to_datum(v: &Val) -> Datum<'_> {
    match v {
        Val::Int(i) | Val::RawInt(i) => Datum::Int(*i),
        Val::Big(b) | Val::RawBig(b) => {
            match crate::dynxtce::wide::to_i128(b) {
                Some(i) => Datum::Int(i),
                None => Datum::Big(b),
            }
        }
        Val::RawU128(u) => match i128::try_from(*u) {
            Ok(i) => Datum::Int(i),
            Err(_) => Datum::UInt(*u),
        },
        Val::Float(x) | Val::RawFloat(x) => Datum::Float(*x),
        Val::Enum(i) => Datum::Enum(*i as i128),
        Val::Bool(b) => Datum::Bool(*b),
        Val::Str(s) => Datum::Str(s),
        Val::Bytes(b) => Datum::Binary(b),
        Val::Agg(_) | Val::Arr(..) | Val::Maybe(..) => {
            unreachable!("a scalar slot")
        }
    }
}

/// Converts a value to a datum as its type has it: a time's float as a
/// time, and a boolean as the text of its oneStringValue or
/// zeroStringValue under `--resolve-open boolean-value:string`.
///
/// # Arguments
///
/// * `v`  - The value, a single one.
/// * `vt` - Its type.
///
/// # Returns
///
/// The datum.
pub(crate) fn typed_datum<'v>(v: &'v Val, vt: &'v VType) -> Datum<'v> {
    match timed_datum(v, vt) {
        Datum::Bool(true) if vt.bool_text => Datum::Str(&vt.one_string),
        Datum::Bool(false) if vt.bool_text => Datum::Str(&vt.zero_string),
        d => d,
    }
}

/// Converts a value to a datum as its type has it, as [`typed_datum`]
/// does, but for a boolean, which stays true or false: for a value
/// decoded alone, whose type [`crate::dynxtce::Mission::decode`] refuses
/// under `--resolve-open boolean-value:string`.
///
/// # Arguments
///
/// * `v`  - The value, a single one.
/// * `vt` - Its type.
///
/// # Returns
///
/// The datum.
pub(crate) fn timed_datum<'v>(v: &'v Val, vt: &VType) -> Datum<'v> {
    match to_datum(v) {
        Datum::Float(x) if crate::dynxtce::time_kind(vt).is_some() => {
            Datum::Time(x)
        }
        d => d,
    }
}

/// Checks a datum against a type's enumeration values and valid ranges,
/// as setting a slot of the type does before it changes the slot.
///
/// # Arguments
///
/// * `vt`    - The type.
/// * `value` - The datum.
/// * `rules` - Which values the mission's `--resolve-open` accepts.
///
/// # Errors
///
/// Range, if it is an integer outside the values a calibrated integer
/// type, or one held as text, holds by its own `sizeInBits` and `signed`,
/// or an uncalibrated one's or an enumeration's IntegerDataEncoding
/// holds, or, rounded, a float type's held in an uncalibrated one;
/// Encode, if such a float isn't a number or is infinite; OutOfRange, if
/// it is outside the type's valid ranges, isn't one of an enumeration's
/// values (unless `unlisted-enum:accept` was given), or is a string with
/// fewer or more characters than its SizeRangeInCharacters allows, or
/// that doesn't match its restrictionPattern.
pub(crate) fn check_datum(
    vt: &VType,
    value: Datum<'_>,
    rules: interp::Rules,
) -> Result<(), SetError> {
    // An enumeration's value is first one of its labels' values, unless
    // unlisted-enum:accept keeps others, and then one its encoding holds.
    if !matches!(value, Datum::Enum(_)) {
        check_size(vt, value)?;
    }
    // A float in an uncalibrated integer encoding must round to an
    // integer the encoding holds, which is its raw value.
    if let Some(f) = float_value(value) {
        if let Some(Err(e)) = interp::float_count(vt, f, rules) {
            let range = float_range(vt, f, rules);
            return Err(range.unwrap_or(SetError::Encode(e)));
        }
    }
    match value {
        Datum::Enum(x) => {
            if !rules.accept_unlisted
                && crate::dynxtce::enum_label(vt, x).is_none()
            {
                return Err(SetError::OutOfRange);
            }
            check_size(vt, value)?;
        }
        Datum::Int(x) if vt.kind == "int" && !vt.wide() => {
            interp::check_valid(vt, &Val::Int(x))
                .map_err(|_| SetError::OutOfRange)?;
        }
        Datum::Int(x) if vt.kind == "float" => {
            interp::check_valid(vt, &Val::Float(x as f64))
                .map_err(|_| SetError::OutOfRange)?;
        }
        Datum::Float(x) | Datum::Time(x) => {
            interp::check_valid(vt, &Val::Float(x))
                .map_err(|_| SetError::OutOfRange)?;
        }
        Datum::Str(s) if !interp::chars_allowed(vt, s) => {
            return Err(SetError::OutOfRange);
        }
        _ => {}
    }
    Ok(())
}

/// Says why a float type's IntegerDataEncoding without a calibrator
/// can't hold a value: the integer it rounds to, as encoding rounds it,
/// is outside the encoding's values.
///
/// # Arguments
///
/// * `vt`    - The slot's type.
/// * `x`     - The value given.
/// * `rules` - How values are rounded, as the mission's `--resolve-open`
///             says.
///
/// # Returns
///
/// The Range error, or `None` where the value rounded isn't an integer
/// of at most 128 bits, such as NaN or an infinity.
fn float_range(vt: &VType, x: f64, rules: interp::Rules) -> Option<SetError> {
    use crate::dynxtce::wide;
    let mode = crate::resolve::rounding(rules.round_all, false);
    let r = crate::packet::rounded(x, mode);
    // 2^127, which no i128 reaches.
    let two_127 = f64::from_bits(u64::from(1023 + 127u32) << 52);
    if !r.is_finite() || r.abs() >= two_127 {
        return None;
    }
    let (of, bits) = RangeOf::of_encoding(vt)?;
    Some(SetError::Range {
        given: wide::from_i128(r as i128),
        bits,
        of,
    })
}

/// Gives the float a datum is, as a float type's slot takes it: a float,
/// or an integer, which such a slot holds as a float.
///
/// # Arguments
///
/// * `d` - The datum.
///
/// # Returns
///
/// The float, or `None` for a datum of any other kind.
fn float_value(d: Datum<'_>) -> Option<f64> {
    match d {
        Datum::Float(f) => Some(f),
        Datum::Int(i) => Some(i as f64),
        _ => None,
    }
}

/// Puts a datum into a slot's storage, checked against its kind and the
/// room it has.
///
/// # Arguments
///
/// * `vt`  - The slot's type.
/// * `cap` - The most bytes the slot holds, for a string or binary slot.
/// * `dst` - The slot's storage.
/// * `d`   - The datum.
///
/// # Errors
///
/// Kind, if the datum is of another kind than the type; OutOfRange, if it
/// is longer than the slot holds, or doesn't fit an enumeration.
pub(crate) fn put_datum(
    vt: &VType,
    cap: usize,
    dst: &mut Val,
    d: Datum<'_>,
) -> Result<(), SetError> {
    let kind = || SetError::Kind {
        want: value_kind_name(vt),
    };
    match (vt.kind.as_str(), d) {
        ("int", Datum::Int(i)) if vt.wide() => {
            interp::put_big(dst, crate::dynxtce::wide::from_i128(i))
        }
        ("int", Datum::Big(b)) if vt.wide() => interp::put_big(dst, *b),
        ("int", Datum::UInt(u)) if vt.wide() => {
            interp::put_big(dst, crate::dynxtce::wide::from_u128(u))
        }
        ("int", Datum::Int(i)) => *dst = Val::Int(i),
        ("enum", Datum::Enum(i)) if vt.wide() => {
            interp::put_big(dst, crate::dynxtce::wide::from_i128(i))
        }
        ("enum", Datum::Enum(i)) => {
            *dst =
                Val::Enum(i64::try_from(i).map_err(|_| SetError::OutOfRange)?)
        }
        ("float", Datum::Float(x)) => *dst = Val::Float(x),
        ("float", Datum::Time(x))
            if crate::dynxtce::time_kind(vt).is_some() =>
        {
            *dst = Val::Float(x)
        }
        ("float", Datum::Int(i)) => *dst = Val::Float(i as f64),
        ("bool", Datum::Bool(b)) if !vt.bool_text => *dst = Val::Bool(b),
        // Under unlisted-enum:accept a boolean's raw value other than 0
        // and 1 is kept as an integer (undefined 13); 0 and 1 are false
        // and true.
        ("bool", Datum::Int(i)) if vt.bool_raw => {
            let bits = match &vt.enc {
                Encoding::Int(e) => e.bits as u32,
                _ => 1,
            };
            if i < 0 || (bits < 128 && i >= 1i128 << bits) {
                return Err(SetError::OutOfRange);
            }
            *dst = match i {
                0 => Val::Bool(false),
                1 => Val::Bool(true),
                _ => Val::Int(i),
            }
        }
        // Under boolean-value:string the value is one of the type's two
        // strings (ambiguous 22).
        ("bool", Datum::Str(s)) if vt.bool_text => {
            *dst = if s == vt.one_string {
                Val::Bool(true)
            } else if s == vt.zero_string {
                Val::Bool(false)
            } else {
                return Err(SetError::OutOfRange);
            }
        }
        ("string", Datum::Str(s)) => {
            if s.len() > cap {
                return Err(SetError::OutOfRange);
            }
            match dst {
                Val::Str(d) => {
                    d.clear();
                    d.push_str(s);
                }
                _ => *dst = Val::Str(s.to_string()),
            }
        }
        ("binary", Datum::Binary(b)) => {
            if b.len() > cap {
                return Err(SetError::OutOfRange);
            }
            match dst {
                Val::Bytes(d) => {
                    d.clear();
                    d.extend_from_slice(b);
                }
                _ => *dst = Val::Bytes(b.to_vec()),
            }
        }
        _ => return Err(kind()),
    }
    Ok(())
}

/// Gives a value's raw value, as [`Store::get_raw`] gives a slot's, from
/// storage that holds values and raw values side by side: a store's, or
/// a current value table's ring of earlier values.
///
/// # Arguments
///
/// * `values` - The values.
/// * `raws`   - The raw values, where unpacking or `set_raw` gave one.
/// * `id`     - Where the value is in both.
/// * `vt`     - Its type.
///
/// # Returns
///
/// The raw value; `NotYetEncoded` for a value whose raw value only
/// encoding works out; `Unset` for no value.
pub(super) fn raw_at<'v>(
    values: &'v Values,
    raws: &'v Values,
    id: i64,
    vt: &'v VType,
) -> RawValue<'v> {
    let not_yet = raws.val(id).is_none()
        && values.val(id).is_some()
        && interp::keeps_raw(vt);
    if not_yet {
        return RawValue::NotYetEncoded;
    }
    match given_raw_at(values, raws, id, vt) {
        Some(d) => RawValue::Value(d),
        None => RawValue::Unset,
    }
}

/// Gives a value's raw value as the program gave it, or as unpacking kept
/// it, as [`Store::given_raw`] gives a slot's, from storage that holds
/// values and raw values side by side.
///
/// # Arguments
///
/// * `values` - The values.
/// * `raws`   - The raw values, where unpacking or `set_raw` gave one.
/// * `id`     - Where the value is in both.
/// * `vt`     - Its type.
///
/// # Returns
///
/// The value, or `None` if there is none.
fn given_raw_at<'v>(
    values: &'v Values,
    raws: &'v Values,
    id: i64,
    vt: &'v VType,
) -> Option<Datum<'v>> {
    match raws.val(id) {
        Some(v) => Some(to_datum(v)),
        None => Some(interp::raw_view(values.val(id)?, vt)),
    }
}

impl Store {
    /// Gives a slot's current value.
    ///
    /// # Arguments
    ///
    /// * `slot` - The slot, which must be this store's mission's.
    ///
    /// # Returns
    ///
    /// The value, or `None` if nothing has set it.
    pub fn get(&self, slot: SlotId) -> Option<Datum<'_>> {
        if slot.mission != self.mission {
            return None;
        }
        let v = self.values.val(slot.index as i64)?;
        Some(typed_datum(v, &self.types[slot.index]))
    }

    /// Gives the current value of each slot of a whole value, such as an
    /// aggregate or array.
    ///
    /// # Arguments
    ///
    /// * `slots` - The slots, which must be this store's mission's.
    /// * `f`     - Called with each slot, in order, and its value: `None`
    ///             if nothing has set it, such as an element past an
    ///             array's count.
    pub fn each(
        &self,
        slots: Slots,
        mut f: impl FnMut(SlotId, Option<Datum<'_>>),
    ) {
        if slots.mission != self.mission {
            return;
        }
        for s in slots.iter() {
            f(s, self.get(s));
        }
    }

    /// Gives a slot the value an ArgumentAssignment fixes, as though the
    /// program had set it, for a block's step that overrides part of the
    /// argument (undefined 60); the value is the mission's own, already
    /// checked when the mission was read.
    ///
    /// # Arguments
    ///
    /// * `slot`  - The slot's place.
    /// * `value` - The value.
    pub(crate) fn put_fixed(&mut self, slot: usize, value: &interp::Val) {
        let mut x = self.values.take(slot as i64);
        x.clone_from(value);
        self.values.put(slot as i64, x);
        self.raws.absent(slot as i64);
        self.raw_set[slot] = false;
        self.program_set[slot] = true;
        self.from_initial[slot] = false;
    }

    /// Gives a slot a value, checked against its type as encoding checks
    /// it.
    ///
    /// # Arguments
    ///
    /// * `slot`  - The slot.
    /// * `value` - The engineering value.
    ///
    /// # Errors
    ///
    /// Kind, if the value is of another kind than the slot's type;
    /// Range, if it is an integer outside the values a calibrated integer
    /// type, or one held as text, holds by its own `sizeInBits` and
    /// `signed` attributes, such as a negative value of an unsigned one,
    /// or that an uncalibrated one's IntegerDataEncoding holds, or a
    /// float, rounded as packing rounds it, outside what a float type's
    /// IntegerDataEncoding without a calibrator holds; Encode, if such a
    /// float isn't a number or is infinite; OutOfRange, if it is outside
    /// the type's valid ranges, isn't one of an enumeration's values
    /// (unless `--resolve-open unlisted-enum:accept` was given), or is
    /// longer than the slot holds; Foreign, for another mission's slot.
    pub fn set(
        &mut self,
        slot: SlotId,
        value: Datum<'_>,
    ) -> Result<(), SetError> {
        if slot.mission != self.mission {
            return Err(SetError::Foreign);
        }
        let i = slot.index;
        let vt = self.types[i].clone();
        // Checked before the slot changes.
        check_datum(&vt, value, self.rules)?;
        // Its raw value, where it has one apart from it that only it
        // gives; check_datum has refused one the encoding can't hold.
        let count = float_value(value)
            .and_then(|f| interp::float_count(&vt, f, self.rules))
            .and_then(Result::ok);
        let mut x = self.values.take(i as i64);
        match put_datum(&vt, self.caps[i], &mut x, value) {
            Ok(()) => {
                if vt.wide() && interp::check_valid(&vt, &x).is_err() {
                    self.values.restore(i as i64, x);
                    return Err(SetError::OutOfRange);
                }
                self.values.put(i as i64, x);
                self.raws.absent(i as i64);
                // A float in an uncalibrated integer encoding has the
                // integer that encoding holds as its raw value, kept
                // where get_raw finds it; packing still packs the value.
                if let Some(d) = count {
                    let mut r = self.raws.take(i as i64);
                    let rt = &self.raw_types[i];
                    match put_datum(rt, self.caps[i], &mut r, d) {
                        Ok(()) => self.raws.put(i as i64, r),
                        Err(_) => self.raws.restore(i as i64, r),
                    }
                }
                self.raw_set[i] = false;
                self.program_set[i] = true;
                self.from_initial[i] = false;
                Ok(())
            }
            Err(e) => {
                let had = self.values.val(i as i64).is_some();
                if had {
                    self.values.put(i as i64, x);
                } else {
                    self.values.restore(i as i64, x);
                }
                Err(e)
            }
        }
    }

    /// Gives a slot's raw value, its encoded value: what the packet held,
    /// before its calibrator, for a calibrated slot, or before its units,
    /// scale and offset, for a time held in an integer or float encoding
    /// (an integer or a float, not a time); the integer an integer
    /// encoding held, such as a boolean's 0 or 1 or an enumeration's
    /// value; the text of a boolean held as text, its `oneStringValue` or
    /// `zeroStringValue`; or what `set_raw` gave. A float set with
    /// [`Store::set`] in an integer encoding without a calibrator gives
    /// the integer that encoding holds for it. A calibrated value or a
    /// time set with [`Store::set`], or holding its initialValue, has no
    /// raw value yet: encoding works it out, and a calibrator may read
    /// the packet's other values, so it is [`RawValue::NotYetEncoded`] until
    /// a packet holding it is unpacked into the store or
    /// [`Store::set_raw`] gives it one.
    ///
    /// # Arguments
    ///
    /// * `slot` - The slot, which must be this store's mission's.
    ///
    /// # Returns
    ///
    /// The raw value; [`RawValue::Unset`] if nothing has set the slot, or
    /// it is another mission's; or [`RawValue::NotYetEncoded`].
    pub fn get_raw(&self, slot: SlotId) -> RawValue<'_> {
        if slot.mission != self.mission {
            return RawValue::Unset;
        }
        let i = slot.index;
        raw_at(&self.values, &self.raws, i as i64, &self.types[i])
    }

    /// Gives a slot's raw value as the program gave it, or as unpacking
    /// kept it, for comparing with what decoding a packet gives: its raw
    /// value where it has one apart from its value, and otherwise its
    /// value as its raw value shows it (see `interp::raw_view`), which
    /// for a calibrated value or a time set with [`Store::set`] is its
    /// engineering value.
    ///
    /// # Arguments
    ///
    /// * `i` - The slot's index.
    ///
    /// # Returns
    ///
    /// The value, or `None` if nothing has set it.
    fn given_raw(&self, i: usize) -> Option<Datum<'_>> {
        given_raw_at(&self.values, &self.raws, i as i64, &self.types[i])
    }

    /// Gives a slot a raw value, which packing writes as it is: it is not
    /// calibrated. It is checked against its encoding, and, unless
    /// [`Store::skip_raw_range_check`] turned that check off, against the
    /// type's valid ranges, as encoding an engineering value checks it:
    /// the ranges `--resolve-open valid-range-domain:raw` applies to the
    /// raw value, or, for a type with no calibrator, its ranges, are
    /// checked now; ranges that apply to the calibrated value are
    /// checked when the packet is packed, against the value the
    /// calibrator gives, since a calibrator may read the packet's other
    /// values. The slot has no engineering value until one is set or
    /// unpacked.
    ///
    /// # Arguments
    ///
    /// * `slot`  - The slot.
    /// * `value` - The raw value: an integer for an integer encoding, a
    ///             float for a float encoding, a time's among them (its
    ///             count, not its seconds).
    ///
    /// # Errors
    ///
    /// Kind, if the value is of another kind than the encoding's;
    /// Range, if it is an integer that the IntegerDataEncoding doesn't
    /// hold; OutOfRange, if it is longer than the slot holds, or lies
    /// outside the valid ranges that apply to it; Foreign, for another
    /// mission's slot.
    pub fn set_raw(
        &mut self,
        slot: SlotId,
        value: Datum<'_>,
    ) -> Result<(), SetError> {
        if slot.mission != self.mission {
            return Err(SetError::Foreign);
        }
        let i = slot.index;
        let rt = self.raw_types[i].clone();
        // Checked before the slot changes, as set checks.
        check_size(&rt, value)?;
        // The ranges are checked on scratch storage first, so that a value
        // they refuse leaves the raw value set before: only a number has
        // ranges, and only a wide one needs the store's room for it.
        if !matches!(value, Datum::Str(_) | Datum::Binary(_)) {
            self.with_scratch(rt.wide(), |y| {
                put_datum(&rt, self.caps[i], y, value)?;
                self.check_raw_range(i, y)
            })?;
        }
        let mut x = self.raws.take(i as i64);
        if let Err(e) = put_datum(&rt, self.caps[i], &mut x, value) {
            // A raw value set before stays, as a refused set leaves the
            // value set before.
            if self.raws.val(i as i64).is_some() {
                self.raws.put(i as i64, x);
            } else {
                self.raws.restore(i as i64, x);
            }
            return Err(e);
        }
        self.raws.put(i as i64, x);
        self.values.absent(i as i64);
        self.raw_set[i] = true;
        self.program_set[i] = true;
        self.from_initial[i] = false;
        Ok(())
    }

    /// Gives a slot a value restored from a save of a current value
    /// table, with the raw value saved with it, if one was: as
    /// [`Store::set`] gives a value, checked as it checks one, but
    /// recorded as unpacking records one, not as the program's.
    ///
    /// # Arguments
    ///
    /// * `slot`  - The slot, which must be this store's mission's.
    /// * `value` - The value.
    /// * `raw`   - Its raw value, if the save holds one apart from it.
    ///
    /// # Errors
    ///
    /// As [`Store::set`]'s, for the value; for the raw value, Kind or
    /// OutOfRange, as putting it in the slot's raw storage refuses it.
    pub(super) fn restore_slot(
        &mut self,
        slot: SlotId,
        value: Datum<'_>,
        raw: Option<Datum<'_>>,
    ) -> Result<(), SetError> {
        self.set(slot, value)?;
        let i = slot.index;
        self.program_set[i] = false;
        let Some(raw) = raw else {
            return Ok(());
        };
        let rt = self.raw_types[i].clone();
        let mut x = self.raws.take(i as i64);
        match put_datum(&rt, self.caps[i], &mut x, raw) {
            Ok(()) => {
                self.raws.put(i as i64, x);
                Ok(())
            }
            Err(e) => {
                self.raws.restore(i as i64, x);
                Err(e)
            }
        }
    }

    /// Checks a value as [`Store::set`] or [`Store::set_raw`] checks it,
    /// without giving it to the slot, so that a whole value can be checked
    /// before any of its slots changes.
    ///
    /// # Arguments
    ///
    /// * `slot`  - The slot.
    /// * `value` - The value.
    /// * `raw`   - Whether it is a raw value, as `set_raw` takes.
    ///
    /// # Errors
    ///
    /// As [`Store::set`]'s, or [`Store::set_raw`]'s for a raw value.
    pub(crate) fn check(
        &self,
        slot: SlotId,
        value: Datum<'_>,
        raw: bool,
    ) -> Result<(), SetError> {
        if slot.mission != self.mission {
            return Err(SetError::Foreign);
        }
        let i = slot.index;
        let vt = if raw {
            &self.raw_types[i]
        } else {
            &self.types[i]
        };
        if raw {
            check_size(vt, value)?;
        } else {
            check_datum(vt, value, self.rules)?;
        }
        self.with_scratch(vt.wide(), |x| {
            put_datum(vt, self.caps[i], x, value)?;
            if raw {
                self.check_raw_range(i, x)?;
            } else if vt.wide() && interp::check_valid(vt, x).is_err() {
                return Err(SetError::OutOfRange);
            }
            Ok(())
        })
    }

    /// Runs a check of a value given for a slot on storage the slot's
    /// own value doesn't use: the store's room for a wide integer, for a
    /// type of more than 64 bits, so that nothing is allocated, or else
    /// storage of its own, which a value of at most 64 bits needs no room
    /// for.
    ///
    /// # Arguments
    ///
    /// * `wide` - Whether the slot's type is of more than 64 bits.
    /// * `f`    - The check, given the storage.
    ///
    /// # Returns
    ///
    /// What the check returns.
    fn with_scratch<R>(&self, wide: bool, f: impl FnOnce(&mut Val) -> R) -> R {
        if wide {
            let mut x = self.scratch.lock().unwrap_or_else(|e| e.into_inner());
            f(&mut x)
        } else {
            f(&mut Val::Bool(false))
        }
    }

    /// Checks a raw value given for a slot against the valid ranges of
    /// the slot's type that apply to it outside a packet, unless
    /// [`Store::skip_raw_range_check`] turned the check off (see
    /// [`Store::set_raw`]).
    ///
    /// # Arguments
    ///
    /// * `i` - The slot's index.
    /// * `x` - The raw value, as the store holds it.
    ///
    /// # Errors
    ///
    /// OutOfRange, if it lies outside them.
    fn check_raw_range(&self, i: usize, x: &Val) -> Result<(), SetError> {
        if self.rules.skip_raw_range {
            return Ok(());
        }
        interp::check_raw_valid(&self.types[i], x, None)
            .map_err(|_| SetError::OutOfRange)
    }

    /// Says whether a raw value given with [`Store::set_raw`] is checked
    /// against its type's valid ranges, when it is set and when it is
    /// packed. The check is made by default; turning it off is the only
    /// way to send a raw value outside them, such as to test how the
    /// other end refuses one. The check against the value's encoding is
    /// made all the same.
    ///
    /// # Arguments
    ///
    /// * `skip` - True to skip the check, false to make it again.
    pub fn skip_raw_range_check(&mut self, skip: bool) {
        self.rules.skip_raw_range = skip;
    }

    /// Says whether [`Store::skip_raw_range_check`] turned the check of
    /// raw values against their valid ranges off.
    ///
    /// # Returns
    ///
    /// True if the check is skipped.
    pub fn skips_raw_range_check(&self) -> bool {
        self.rules.skip_raw_range
    }

    /// Takes a slot's value away.
    ///
    /// # Arguments
    ///
    /// * `slot` - The slot, which must be this store's mission's.
    pub fn clear(&mut self, slot: SlotId) {
        if slot.mission == self.mission {
            self.values.absent(slot.index as i64);
            self.raws.absent(slot.index as i64);
            self.raw_set[slot.index] = false;
            self.program_set[slot.index] = false;
            self.from_initial[slot.index] = false;
        }
    }

    /// Makes the values a packet decoded into a scratch the current ones.
    ///
    /// # Arguments
    ///
    /// * `scratch` - What unpacking gave.
    ///
    /// # Errors
    ///
    /// Foreign, if the scratch is another mission's; HeldTwice, leaving
    /// the store as it was, if the packet holds more than one value of
    /// a parameter under `--resolve-open instance-zero:reject`.
    pub fn commit(&mut self, scratch: &Scratch) -> Result<(), SetError> {
        if scratch.mission != self.mission {
            return Err(SetError::Foreign);
        }
        if let Some(index) = scratch.twice {
            return Err(SetError::HeldTwice {
                slot: SlotId {
                    mission: self.mission,
                    index,
                },
            });
        }
        for &i in &scratch.touched {
            let id = i as i64;
            for (dst, src) in [
                (&mut self.values, &scratch.values),
                (&mut self.raws, &scratch.raws),
            ] {
                match src.val(id) {
                    Some(v) => {
                        let mut x = dst.take(id);
                        assign(&mut x, v);
                        dst.put(id, x);
                    }
                    None => dst.absent(id),
                }
            }
            self.raw_set[i] = false;
            self.program_set[i] = false;
            self.from_initial[i] = false;
        }
        for &w in &scratch.touched_wholes {
            let id = w as i64;
            match scratch.wholes.val(id) {
                Some(v) => {
                    let mut x = self.wholes.take(id);
                    assign(&mut x, v);
                    self.wholes.put(id, x);
                }
                None => self.wholes.absent(id),
            }
        }
        Ok(())
    }

    /// Records, for a current value table's commit, the first copy of
    /// each parameter that conditions read from the table and that the
    /// scratch's packet holds more than once, under `--resolve-open
    /// instance-zero:last` (see [`Scratch::copied`]), for the table to
    /// keep among its earlier values before [`Store::commit`] records the
    /// last copy.
    ///
    /// # Arguments
    ///
    /// * `scratch` - The scratch, not yet committed, of this store's
    ///               mission.
    pub(super) fn commit_copies(&mut self, scratch: &Scratch) {
        for &(i, _) in &scratch.copied {
            let id = i as i64;
            for (dst, src) in [
                (&mut self.values, &scratch.copies),
                (&mut self.raws, &scratch.copies_raw),
            ] {
                match src.val(id) {
                    Some(v) => {
                        let mut x = dst.take(id);
                        assign(&mut x, v);
                        dst.put(id, x);
                    }
                    None => dst.absent(id),
                }
            }
        }
    }
}

impl Scratch {
    /// Forgets the packet it holds, before another is measured or
    /// unpacked into it: no slot set, no validity judged, no packet.
    fn forget(&mut self) {
        for &i in &self.touched {
            self.judged[i] = Validity::Unjudged;
        }
        self.touched.clear();
        self.touched_wholes.clear();
        self.copied.clear();
        self.twice = None;
        self.last = None;
    }
}

impl Mission {
    /// Makes a store for the mission's slots, with all the storage
    /// packing them needs: each with its initialValue, if it has one;
    /// under `--resolve-open argument-no-value:zero`, an argument's with
    /// none with zero, or empty; and any other with no value.
    ///
    /// # Returns
    ///
    /// The store.
    pub fn store(&self) -> Store {
        let mut store = Store {
            mission: self.id,
            types: self.slot_types.clone(),
            raw_types: self.slot_raw_types.clone(),
            caps: self.slot_caps.clone(),
            values: Values::like(&self.slot_templates),
            raws: Values::like(&self.slot_raw_templates),
            raw_set: vec![false; self.slots.len()],
            program_set: vec![false; self.slots.len()],
            from_initial: vec![false; self.slots.len()],
            work: Mutex::new(Workspace::new(&self.plan)),
            scratch: Mutex::new(Val::Big(Box::new(
                crate::dynxtce::wide::from_i128(0),
            ))),
            wholes: Values::like(&self.whole_templates),
            rules: self.plan.rules,
        };
        // The slots with an initialValue start with it.
        for (index, init) in self.slot_initials.iter().enumerate() {
            let Some(lit) = init else {
                continue;
            };
            let vt = &self.slot_types[index];
            let mut wide = None;
            let d = crate::dynxtce::text::lit_datum(vt, lit, &mut wide)
                .expect("a scalar's value, which its type holds");
            let slot = SlotId {
                mission: self.id,
                index,
            };
            store
                .set(slot, d)
                .expect("an initialValue the parser checked");
            // A value the program didn't give: one an include condition
            // leaves out isn't lost (undefined 97). It is still checked
            // against a value a node fixes, as one the store holds.
            store.program_set[index] = false;
            store.from_initial[index] = true;
        }
        // Under argument-no-value:zero, an argument with no initialValue
        // starts with its storage's zero, or empty, as the generated code
        // starts it; packing checks it as it checks any value.
        for &i in &self.slot_zeros {
            let x = store.values.take(i as i64);
            store.values.put(i as i64, x);
        }
        store
    }

    /// Makes a scratch for unpacking packets into, with all the storage
    /// unpacking needs.
    ///
    /// # Returns
    ///
    /// The scratch.
    pub fn scratch(&self) -> Scratch {
        Scratch {
            mission: self.id,
            work: Workspace::new(&self.plan),
            values: Values::like(&self.slot_templates),
            raws: Values::like(&self.slot_raw_templates),
            touched: Vec::with_capacity(self.slots.len()),
            judged: vec![Validity::Unjudged; self.slots.len()],
            last: None,
            wholes: Values::like(&self.whole_templates),
            touched_wholes: Vec::with_capacity(self.whole_templates.len()),
            copies: Values::like(&self.slot_templates),
            copies_raw: Values::like(&self.slot_raw_templates),
            copied: Vec::with_capacity(self.slots.len()),
            twice: None,
            outputs: Mutex::new(vec![0.0; self.most_outputs]),
        }
    }

    /// Lists what each container and meta-command uses that the codec
    /// doesn't run yet, so that a program can refuse a mission before it
    /// starts.
    ///
    /// # Returns
    ///
    /// For each concrete node that can't be packed or unpacked, its path
    /// and what it uses.
    pub fn unsupported(&self) -> Vec<String> {
        self.nodes
            .iter()
            .filter(|n| {
                !n.node.get(self.plan.recs()).abstract_
                    && n.node.get(self.plan.recs()).error.is_none()
            })
            .filter_map(|n| {
                let w = self.plan.unsupported(&n.node)?;
                Some(self.reason(w).to_string())
            })
            .collect()
    }

    /// Finds the handle of a node.
    ///
    /// # Arguments
    ///
    /// * `n` - The node.
    ///
    /// # Returns
    ///
    /// Its handle.
    fn node_id(&self, n: &Shared<Node>) -> NodeId {
        let index = self
            .nodes
            .iter()
            .position(|e| e.node.same(n))
            .expect("a node of the mission");
        NodeId {
            mission: self.id,
            index,
        }
    }

    /// Measures a packet from its first bytes, for a program reading
    /// packets of a container whose size varies from a stream: whether
    /// they are too few to tell, how long the packet is, or that they
    /// can't start such a packet. It decodes as [`Mission::unpack`] does,
    /// allocating nothing, and leaves nothing in the scratch to commit.
    ///
    /// # Arguments
    ///
    /// * `node`    - The container or meta-command.
    /// * `bytes`   - The bytes so far.
    /// * `scratch` - Storage for decoding; what it held is cleared.
    ///
    /// # Returns
    ///
    /// `Need(n)` if decoding ran out of bytes (at least `n` more are
    /// needed), `Length(n)` if the packet decodes and is `n` bytes long,
    /// or `Not` if the bytes can't start such a packet: its criteria
    /// don't hold, or it doesn't decode for another reason.
    ///
    /// # Errors
    ///
    /// Unsupported, if it is of a kind the codec doesn't run yet; Foreign,
    /// for another mission's node or scratch; Packet, with Undecodable, if
    /// it is a command whose include condition compares an argument that
    /// comes after it (`--resolve-open forward-condition:given-value`).
    pub fn measure(
        &self,
        node: NodeId,
        bytes: &[u8],
        scratch: &mut Scratch,
    ) -> Result<Measured, RunError> {
        self.measure_in(node, bytes, None, scratch)
    }

    /// Measures a packet from its first bytes, as [`Mission::measure`]
    /// does, reading what its conditions read from the current value
    /// table (CVT) from a table: see [`Mission::unpack_with`].
    ///
    /// # Arguments
    ///
    /// * `node`    - The container or meta-command.
    /// * `bytes`   - The bytes so far.
    /// * `cvt`     - The table, read through a guard held for the call.
    /// * `scratch` - Storage for decoding; what it held is cleared.
    ///
    /// # Returns
    ///
    /// As [`Mission::measure`]'s.
    ///
    /// # Errors
    ///
    /// As [`Mission::measure`]'s; Foreign for a table of another mission;
    /// Packet, with NoValueYet naming the parameter, if a condition reads
    /// a value the table has none of yet, under `--resolve-open
    /// no-value-yet-decode:packet-error` (undefined 129).
    pub fn measure_with(
        &self,
        node: NodeId,
        bytes: &[u8],
        cvt: &impl CvtLook,
        scratch: &mut Scratch,
    ) -> Result<Measured, RunError> {
        self.measure_in(node, bytes, Some(cvt), scratch)
    }

    /// Measures a packet, for [`Mission::measure`] and
    /// [`Mission::measure_with`].
    ///
    /// # Arguments
    ///
    /// * `node`    - The container or meta-command.
    /// * `bytes`   - The bytes so far.
    /// * `table`   - The values of the current value table, if given.
    /// * `scratch` - Storage for decoding.
    ///
    /// # Returns
    ///
    /// As [`Mission::measure`]'s.
    ///
    /// # Errors
    ///
    /// As [`Mission::measure_with`]'s; Unsupported, without a table, for
    /// a packet whose conditions read one.
    fn measure_in(
        &self,
        node: NodeId,
        bytes: &[u8],
        table: Option<&dyn CvtLook>,
        scratch: &mut Scratch,
    ) -> Result<Measured, RunError> {
        if node.mission != self.id || scratch.mission != self.id {
            return Err(RunError::Foreign);
        }
        scratch.forget();
        if let Some(w) = self.unsupported_reason(node, false) {
            return Err(RunError::Unsupported(w));
        }
        let n = &self.nodes[node.index].node;
        let classifying = n.get(self.plan.recs()).declared_abstract();
        self.feed(node, classifying, table, &mut scratch.work)?;
        let got = if classifying {
            interp::classify(n, bytes, &self.plan, &mut scratch.work)
        } else {
            Ok(interp::decode(n, bytes, &self.plan, &mut scratch.work))
        };
        scratch.work.fed = false;
        let got = got.map_err(RunError::Unsupported)?;
        Ok(match got {
            Ok(d) => Measured::Length(d.used),
            // Such a packet may start there, but can't be decoded.
            Err(e) if e.kind() == "Undecodable" => {
                return Err(RunError::Packet(e));
            }
            // So may one whose condition reads a value the current value
            // table has none of, under no-value-yet-decode:packet-error.
            Err(e) if e.kind() == "NoValueYet" => {
                return Err(self.codec_error(e, &scratch.work));
            }
            Err(e) if e.kind() == "Truncated" => Measured::Need(
                scratch.work.wanted.saturating_sub(bytes.len()).max(1),
            ),
            Err(_) => Measured::Not,
        })
    }

    /// Unpacks a packet of a container or meta-command into a scratch;
    /// for an abstract one, the packet is classified as the first of
    /// those derived from it whose criteria match. Nothing is set unless
    /// the whole packet decodes: commit the scratch to a store to set the
    /// values.
    ///
    /// # Arguments
    ///
    /// * `node`    - The container or meta-command.
    /// * `bytes`   - The packet.
    /// * `scratch` - Where its values go; what it held before is replaced.
    ///
    /// # Returns
    ///
    /// The concrete container or meta-command it is.
    ///
    /// # Errors
    ///
    /// Packet, if it doesn't decode; Unsupported, if it is of a kind the
    /// codec doesn't run yet; Foreign, for another mission's node or
    /// scratch.
    pub fn unpack(
        &self,
        node: NodeId,
        bytes: &[u8],
        scratch: &mut Scratch,
    ) -> Result<NodeId, RunError> {
        self.unpack_as(node, bytes, None, scratch, false)
    }

    /// Unpacks a packet as [`Mission::unpack`] does, reading each value
    /// a condition reads that the packet doesn't carry -- an
    /// IncludeCondition's, a RestrictionCriteria's, a context
    /// calibrator's, a DiscreteLookup's, and those of the packet's alarms
    /// and ValidityConditions -- from a current value table (CVT), as the
    /// parameter's last recorded value, as the Green Book reads such a
    /// reference (CCSDS 660.1-G-2, 3.4.4, p. 3-18; undefined 168). The
    /// values are copied from the table as the packet is unpacked, so
    /// that every condition of the packet, those that [`Mission::judge`],
    /// [`Mission::validity`], [`Mission::alarms`] and
    /// [`Mission::monitor_alarms`] evaluate afterwards too, reads one
    /// state of the table; commit the scratch to the table afterwards,
    /// once the guard is dropped. Nothing allocates.
    ///
    /// # Arguments
    ///
    /// * `node`    - The container or meta-command.
    /// * `bytes`   - The packet.
    /// * `cvt`     - The table, read through a guard held for the call,
    ///               such as [`Cvt::read`] gives.
    /// * `scratch` - Where its values go; what it held before is replaced.
    ///
    /// # Returns
    ///
    /// The concrete container or meta-command it is.
    ///
    /// # Errors
    ///
    /// As [`Mission::unpack`]'s; Foreign for a table of another mission;
    /// Packet, with NoValueYet naming the parameter, if a condition reads
    /// a value the table has none of yet, under `--resolve-open
    /// no-value-yet-decode:packet-error` (undefined 129).
    ///
    /// [`Cvt::read`]: crate::dynxtce::Cvt::read
    pub fn unpack_with(
        &self,
        node: NodeId,
        bytes: &[u8],
        cvt: &impl CvtLook,
        scratch: &mut Scratch,
    ) -> Result<NodeId, RunError> {
        self.unpack_as(node, bytes, Some(cvt), scratch, false)
    }

    /// Recognises and unpacks a packet from a container or meta-command,
    /// abstract or not, into a scratch: as [`Mission::unpack`] does, but
    /// from a container that isn't abstract too, the packet is the first
    /// of those derived from it whose criteria match, or the container
    /// itself where none does. Under `--resolve-open
    /// non-abstract-base:base` decoding goes no further down than a
    /// container that isn't abstract, and under `reject` such a container
    /// that others derive from is refused already (ambiguous 24). Nothing
    /// is set unless the whole packet decodes.
    ///
    /// # Arguments
    ///
    /// * `node`    - The container or meta-command to start from.
    /// * `bytes`   - The packet.
    /// * `scratch` - Where its values go; what it held before is replaced.
    ///
    /// # Returns
    ///
    /// The concrete container or meta-command it is.
    ///
    /// # Errors
    ///
    /// As [`Mission::unpack`]'s.
    pub fn classify(
        &self,
        node: NodeId,
        bytes: &[u8],
        scratch: &mut Scratch,
    ) -> Result<NodeId, RunError> {
        self.unpack_as(node, bytes, None, scratch, true)
    }

    /// Recognises and unpacks a packet as [`Mission::classify`] does,
    /// reading what its conditions read that the packet doesn't carry
    /// from a current value table (CVT), as [`Mission::unpack_with`]
    /// does.
    ///
    /// # Arguments
    ///
    /// * `node`    - The container or meta-command to start from.
    /// * `bytes`   - The packet.
    /// * `cvt`     - The table, read through a guard held for the call.
    /// * `scratch` - Where its values go; what it held before is replaced.
    ///
    /// # Returns
    ///
    /// The concrete container or meta-command it is.
    ///
    /// # Errors
    ///
    /// As [`Mission::unpack_with`]'s.
    pub fn classify_with(
        &self,
        node: NodeId,
        bytes: &[u8],
        cvt: &impl CvtLook,
        scratch: &mut Scratch,
    ) -> Result<NodeId, RunError> {
        self.unpack_as(node, bytes, Some(cvt), scratch, true)
    }

    /// Copies the values that a packet's conditions read from the current
    /// value table (CVT) into a workspace, before it is decoded or
    /// encoded, and marks them for decoding to keep; or, given no table,
    /// refuses a packet whose conditions read one. Copying allocates
    /// nothing: each value's storage has its slot's room.
    ///
    /// # Arguments
    ///
    /// * `node`     - The container or meta-command.
    /// * `classify` - Whether the packet is classified among the
    ///                containers derived from it, whose conditions are
    ///                read too.
    /// * `table`    - The table's values, if given.
    /// * `ws`       - The workspace.
    ///
    /// # Errors
    ///
    /// Foreign, for a table of another mission; Unsupported, without a
    /// table, for a packet whose conditions read one, naming the
    /// functions that take one.
    fn feed(
        &self,
        node: NodeId,
        classify: bool,
        table: Option<&dyn CvtLook>,
        ws: &mut Workspace,
    ) -> Result<(), RunError> {
        let Some(cvt) = table else {
            let e = &self.nodes[node.index];
            let needs = if classify { e.table_below } else { e.table };
            return match needs {
                Some(w) => Err(RunError::Unsupported(w)),
                None => Ok(()),
            };
        };
        let store = cvt.store();
        if store.mission != self.id {
            return Err(RunError::Foreign);
        }
        for t in &self.table_slots {
            let id = t.id;
            let slot = SlotId {
                mission: self.id,
                index: t.slot,
            };
            if t.back > 0 {
                // An earlier value, from the slot's ring. A table of this
                // mission keeps every ring its references reach, so only
                // another mission's refuses.
                let entry =
                    cvt.earlier(slot, t.back).map_err(|_| RunError::Foreign)?;
                let value = match entry.value {
                    // Withheld, under withheld-across-packets:no-value.
                    Some(_)
                        if t.withheld
                            && entry.validity == Validity::Invalid =>
                    {
                        None
                    }
                    v => v,
                };
                match value {
                    Some(d) => {
                        let mut v = ws.vals.take(id);
                        let vt = &self.slot_types[t.slot];
                        // The ring holds values of the slot's type, in its
                        // room: one it can't hold comes only from another
                        // mission's table.
                        if put_datum(vt, self.slot_caps[t.slot], &mut v, d)
                            .is_err()
                        {
                            ws.vals.restore(id, v);
                            return Err(RunError::Foreign);
                        }
                        ws.vals.put(id, v);
                        if t.raw && !self.feed_raw(t, entry.raw, ws)? {
                            ws.vals.absent(id);
                        }
                    }
                    None => ws.vals.absent(id),
                }
                continue;
            }
            let withheld = t.withheld
                && cvt.entry(slot).map_err(|_| RunError::Foreign)?.validity
                    == Validity::Invalid;
            match store.values.val(t.slot as i64) {
                Some(x) if !withheld => {
                    let mut v = ws.vals.take(id);
                    assign(&mut v, x);
                    ws.vals.put(id, v);
                    if t.raw && !self.feed_raw(t, store.get_raw(slot), ws)? {
                        ws.vals.absent(id);
                    }
                }
                _ => ws.vals.absent(id),
            }
        }
        ws.fed = true;
        Ok(())
    }

    /// Copies the raw value of a value read from the current value table
    /// in beside it, for a condition that compares the raw value.
    ///
    /// # Arguments
    ///
    /// * `t`   - The value read, and the slot it is read from.
    /// * `raw` - The raw value the table holds of it.
    /// * `ws`  - The workspace, holding the value already.
    ///
    /// # Returns
    ///
    /// Whether it has one: a value no packet gave has none until
    /// something encodes it, which `--resolve-open
    /// raw-of-unencoded:no-value` reads as no value (incomplete 35).
    ///
    /// # Errors
    ///
    /// Foreign, for a raw value the slot's raw type can't hold, which only
    /// another mission's table gives.
    fn feed_raw(
        &self,
        t: &crate::dynxtce::TableSlot,
        raw: RawValue<'_>,
        ws: &mut Workspace,
    ) -> Result<bool, RunError> {
        let RawValue::Value(d) = raw else {
            return Ok(false);
        };
        let rt = &self.slot_raw_types[t.slot];
        let cap = match rt.kind.as_str() {
            "string" => interp::str_cap(rt),
            "binary" => interp::bytes_cap(rt),
            _ => 0,
        };
        let mut k = ws.vals.take_kept(t.id);
        let got = put_datum(rt, cap, &mut k, d);
        ws.vals.put_kept(t.id, k);
        got.map_err(|_| RunError::Foreign)?;
        Ok(true)
    }

    /// Unpacks a packet into a scratch, for [`Mission::unpack`],
    /// [`Mission::classify`] and their `_with` forms.
    ///
    /// # Arguments
    ///
    /// * `node`     - The container or meta-command.
    /// * `bytes`    - The packet.
    /// * `table`    - The values of the current value table its
    ///                conditions read, if given; without one, a packet
    ///                that reads it is refused.
    /// * `scratch`  - Where its values go.
    /// * `classify` - Whether a node that isn't abstract is classified
    ///                among those derived from it, as an abstract one
    ///                always is.
    ///
    /// # Returns
    ///
    /// The concrete container or meta-command it is.
    ///
    /// # Errors
    ///
    /// As [`Mission::unpack`]'s.
    fn unpack_as(
        &self,
        node: NodeId,
        bytes: &[u8],
        table: Option<&dyn CvtLook>,
        scratch: &mut Scratch,
        classify: bool,
    ) -> Result<NodeId, RunError> {
        if node.mission != self.id || scratch.mission != self.id {
            return Err(RunError::Foreign);
        }
        scratch.forget();
        if let Some(w) = self.unsupported_reason(node, false) {
            return Err(RunError::Unsupported(w));
        }
        let n = &self.nodes[node.index].node;
        let classify = classify || n.get(self.plan.recs()).declared_abstract();
        self.feed(node, classify, table, &mut scratch.work)?;
        let got = if classify {
            interp::classify(n, bytes, &self.plan, &mut scratch.work)
        } else {
            Ok(interp::decode(n, bytes, &self.plan, &mut scratch.work))
        };
        scratch.work.fed = false;
        let got = got.map_err(RunError::Unsupported)?;
        let d = got.map_err(|e| self.codec_error(e, &scratch.work))?;
        // The bytes are the packet: any after it are refused unless
        // trailing-data:ignore-trailing (undefined 92).
        if d.used < bytes.len() && !self.plan.ignore_trailing {
            let key = &self.nodes[node.index].node.get(self.plan.recs()).key;
            return Err(RunError::Packet(interp::trailing(&self.plan, key)));
        }
        let id = self.node_id(&d.node);
        let dn = d.node.get(self.plan.recs());
        for (_, l) in &dn.fields {
            self.keep(l.get(self.plan.recs()), scratch);
        }
        // instance 0 is a parameter's: a meta-command's arguments have
        // no instances.
        let pick =
            (dn.kind == "tm").then(|| self.resolve.is("instance-zero", "last"));
        self.keep_unheld(&dn.fields, pick, scratch);
        self.keep_first_copies(id.index, scratch);
        if dn.kind == "tm" && self.resolve.is("instance-zero", "reject") {
            scratch.twice = self.held_twice(&dn.fields, scratch);
        }
        // The values packing computes, packet lengths and checksums, and
        // those its inheritance fixes, which a program may still read.
        for l in &self.nodes[id.index].kept {
            self.keep(l.get(self.plan.recs()), scratch);
        }
        scratch.last = Some(id.index);
        Ok(id)
    }

    /// Gives the containers a packet of a container also is, under
    /// `--resolve-open non-abstract-base:both` (ambiguous 24): the bases
    /// it derives from that aren't abstract, nearest first. A packet that
    /// [`Mission::unpack`] or [`Mission::classify`] finds to be a
    /// container is each of these as well, whose values it holds.
    ///
    /// # Arguments
    ///
    /// * `node` - The container.
    ///
    /// # Returns
    ///
    /// The containers, none under the other readings, for a container
    /// without such a base, or for another mission's node.
    pub fn also(&self, node: NodeId) -> impl Iterator<Item = NodeId> + '_ {
        let list: &[usize] = if node.mission == self.id {
            &self.nodes[node.index].also
        } else {
            &[]
        };
        list.iter().map(move |&index| NodeId {
            mission: self.id,
            index,
        })
    }

    /// Gives a parameter's or argument's slots the value of the field of
    /// it that instance 0 is in a container's packet just decoded, among
    /// the fields of the slots' shape the packet holds (contradictory 28;
    /// the user, 2026-12-26 and 2026-12-27): the first, or the last under
    /// `--resolve-open instance-zero:last`, whichever field holds the
    /// slots, an entry an IndirectParameterRefEntry chose among them. In
    /// a meta-command's, whose arguments have no instances, the field
    /// holding the slots gives them their value, or where it is absent
    /// the first other field of it the packet holds.
    ///
    /// # Arguments
    ///
    /// * `fields`  - The packet's fields, in order.
    /// * `pick`    - In a container, whether instance 0 is the last value
    ///               (`Some(true)`) or the first (`Some(false)`); `None`
    ///               in a meta-command.
    /// * `scratch` - The scratch, which decoding filled.
    fn keep_unheld(
        &self,
        fields: &[(String, Shared<Local>)],
        pick: Option<bool>,
        scratch: &mut Scratch,
    ) {
        let recs = self.plan.recs();
        let there = |l: &Local, scratch: &Scratch| {
            scratch.work.vals.val(l.id).is_some()
        };
        for (i, (_, f)) in fields.iter().enumerate() {
            let l = f.get(recs);
            // The field holding the slots has given them its value.
            if self.whole_of(l).is_none() || !there(l, scratch) {
                continue;
            }
            let Some(run) = self.param_run(l) else {
                continue;
            };
            // Given instead by a field nearer the end instance 0 counts
            // from, or, in a meta-command, by the field holding the
            // slots.
            let given = fields.iter().enumerate().any(|(j, (_, g))| {
                let g = g.get(recs);
                let nearer = match pick {
                    Some(true) => j > i,
                    Some(false) => j < i,
                    None => j < i || self.whole_of(g).is_none(),
                };
                g.key == l.key
                    && nearer
                    && self.param_run(g) == Some(run)
                    && there(g, scratch)
            });
            if !given {
                self.keep_slots(l, run, scratch);
            }
        }
    }

    /// Finds a parameter of which a container's packet just decoded
    /// holds more than one value of the parameter's own shape, as
    /// `--resolve-open instance-zero:reject` refuses to choose which the
    /// store keeps (contradictory 28; the user, 2026-12-27). An entry
    /// that holds only some of an array's elements, and one the packet
    /// leaves out, don't count.
    ///
    /// # Arguments
    ///
    /// * `fields`  - The packet's fields, in order.
    /// * `scratch` - The scratch, which decoding filled.
    ///
    /// # Returns
    ///
    /// The parameter's first slot, or `None` if there is none such.
    fn held_twice(
        &self,
        fields: &[(String, Shared<Local>)],
        scratch: &Scratch,
    ) -> Option<usize> {
        let recs = self.plan.recs();
        let present = |l: &Local| {
            scratch.work.vals.val(l.id).is_some() && self.param_run(l).is_some()
        };
        for (i, (_, f)) in fields.iter().enumerate() {
            let l = f.get(recs);
            if !present(l) {
                continue;
            }
            let again = fields[i + 1..].iter().any(|(_, g)| {
                let g = g.get(recs);
                g.key == l.key && present(g)
            });
            if again {
                return self.param_run(l).map(|(first, _)| first);
            }
        }
        None
    }

    /// Keeps a value a packet just decoded in a scratch, in its slots, or
    /// whole when it has none; an absent value keeps the one it had.
    ///
    /// # Arguments
    ///
    /// * `l`       - The value's local.
    /// * `scratch` - The scratch, which decoding filled.
    fn keep(&self, l: &Local, scratch: &mut Scratch) {
        let vt = l.vt();
        if let Some(w) = self.whole_of(l) {
            // A field with no slots keeps its whole value.
            let Some(v) = scratch.work.vals.val(l.id) else {
                return;
            };
            let mut x = scratch.wholes.take(w as i64);
            assign(&mut x, v);
            scratch.wholes.put(w as i64, x);
            scratch.touched_wholes.push(w);
            return;
        }
        let run = match self.field_run(l) {
            Some(Run::Slots(first, count)) => (first, count),
            Some(Run::View(view)) => {
                // Absent: it keeps the value it had.
                if let Some(v) = scratch.work.vals.val(l.id) {
                    let rt = self.plan.raw_type(l.id).unwrap_or(vt);
                    let r = scratch.work.raws.val(l.id);
                    scatter_view(vt, Some(v), view, &mut scratch.values);
                    scatter_view(rt, r, view, &mut scratch.raws);
                    for &f in &view.elems {
                        scratch.touched.extend(f..f + view.each);
                    }
                }
                return;
            }
            None => return,
        };
        self.keep_slots(l, run, scratch);
    }

    /// Keeps, under `--resolve-open instance-zero:last`, the first copy
    /// of each parameter that conditions read from the current value
    /// table and that a packet just decoded holds more than once, for a
    /// table's commit to record among the earlier values before the last
    /// copy, which the scratch's slots hold (see [`Scratch::copies`]). A
    /// parameter the packet holds only one copy of this time keeps
    /// nothing here.
    ///
    /// # Arguments
    ///
    /// * `node`    - The place of the packet's node among the nodes.
    /// * `scratch` - The scratch, which decoding filled.
    fn keep_first_copies(&self, node: usize, scratch: &mut Scratch) {
        for c in &self.last_copies[node] {
            let (first, count) = (&c.first, &c.count);
            let vals = &scratch.work.vals;
            let mut held =
                c.copies.iter().filter(|(id, _)| vals.val(*id).is_some());
            let Some((id, vt)) = held.next() else {
                continue;
            };
            let (id, more) = (*id, held.count() as u64);
            // One copy alone is the value the slots hold, and no earlier.
            if more == 0 {
                continue;
            }
            let mut at = *first;
            let v = scratch.work.vals.val(id);
            scatter(vt, v, &mut scratch.copies, &mut at);
            let mut at = *first;
            match scratch.work.raws.val(id) {
                Some(r) => {
                    let rt = self.plan.raw_type(id).expect("a raw type");
                    scatter(rt, Some(r), &mut scratch.copies_raw, &mut at);
                }
                None => {
                    for i in *first..first + count {
                        scratch.copies_raw.absent(i as i64);
                    }
                }
            }
            scratch
                .copied
                .extend((*first..first + count).map(|i| (i, more)));
        }
    }

    /// Keeps a value a packet just decoded in a scratch in a run of
    /// slots; an absent value leaves them as they were.
    ///
    /// # Arguments
    ///
    /// * `l`       - The value's local.
    /// * `run`     - The first slot and how many, of the value's shape.
    /// * `scratch` - The scratch, which decoding filled.
    fn keep_slots(
        &self,
        l: &Local,
        run: (usize, usize),
        scratch: &mut Scratch,
    ) {
        let vt = l.vt();
        let (first, count) = run;
        // Absent: it keeps the value it had.
        let Some(v) = scratch.work.vals.val(l.id) else {
            return;
        };
        let mut at = first;
        scatter(vt, Some(v), &mut scratch.values, &mut at);
        let mut at = first;
        match scratch.work.raws.val(l.id) {
            Some(r) => {
                let rt = self.plan.raw_type(l.id).expect("a raw type");
                scatter(rt, Some(r), &mut scratch.raws, &mut at);
            }
            None => {
                for i in first..first + count {
                    scratch.raws.absent(i as i64);
                }
            }
        }
        scratch.touched.extend(first..first + count);
    }

    /// Finds the fields of the mission's packets that have no slots,
    /// such as the copies of repeated containers and the raw fields of
    /// values an entry list holds only some segments of, and makes
    /// storage for each one's whole value, so that a packet unpacked
    /// into a store packs again.
    pub(crate) fn find_wholes(&mut self) {
        let mut groups = std::collections::HashMap::new();
        let mut by_id = std::collections::HashMap::new();
        let mut templates = Vec::new();
        for n in &self.nodes {
            let holders = super::slot_holders(
                &n.node,
                &self.model.recs,
                self.resolve.is("instance-zero", "last"),
            );
            for (_, l) in &n.node.get(&self.model.recs).fields {
                let l = l.get(&self.model.recs);
                // An entry that holds part of its argument reads the
                // argument's slots.
                if self.views.contains_key(&l.id) {
                    continue;
                }
                let t = self.plan.template(l.vt());
                let later = self.copy_names.later.contains(&l.id);
                // Values of one parameter in alternatives laid over one
                // another share its slots, as decoding refuses them where
                // they differ.
                let shared = later || self.plan.twin(l.id);
                if !holders.contains(&l.id)
                    && !(shared && self.slot_run(l).is_some())
                {
                    // A second copy of the same value in one packet with no
                    // slots of its own has storage of its own.
                    by_id.insert(l.id, templates.len());
                    templates.push(t);
                } else if self.slot_run(l).is_none() {
                    // Shared by the packets whose values of it are of the
                    // same shape.
                    let w = *groups
                        .entry((l.key.clone(), shape(&t)))
                        .or_insert_with(|| {
                            templates.push(t);
                            templates.len() - 1
                        });
                    by_id.insert(l.id, w);
                }
            }
        }
        self.whole_by_id = by_id;
        self.whole_templates = templates;
    }

    /// Finds, for each node, the value each of its slots must hold: the
    /// constant an `==` criterion compares it with, whether an argument
    /// assignment's or a restriction criterion's, and whether the codec
    /// writes it or checks it. A slot a field reads takes its value
    /// before one only a fixed value shares; the first found wins.
    pub(crate) fn find_required(&mut self) {
        // Each criterion alone is named, for the errors about it.
        let model = Arc::clone(&self.model);
        for n in &self.nodes {
            let all = n.node.all_items(&model.recs);
            for it in crate::model::walk(&all, true, &model.recs) {
                match it {
                    crate::model::Item::Require(r) => {
                        self.plan.register_terms(&r)
                    }
                    crate::model::Item::Value(v) => self
                        .plan
                        .register_type_terms(v.local.get(&model.recs).vt()),
                    _ => {}
                }
            }
        }
        let recs = &self.model.recs;
        let mut out = std::collections::HashMap::new();
        for (ni, n) in self.nodes.iter().enumerate() {
            let nb = n.node.get(recs);
            let mut put = |slot: usize, lit: &Lit| {
                out.entry((ni, slot)).or_insert_with(|| {
                    let mut v = self.slot_templates[slot].clone();
                    interp::lit_assign(&mut v, &self.slot_types[slot], lit);
                    v
                });
            };
            // The checks on fields, such as a conditional copy's.
            let items = crate::model::walk(&n.node.all_items(recs), true, recs);
            for it in &items {
                let crate::model::Item::Require(r) = it else {
                    continue;
                };
                for (l, path, lit) in constants(&r.criteria, recs) {
                    let l = l.get(recs);
                    if self.whole_by_id.contains_key(&l.id) {
                        continue;
                    }
                    let Some((first, count)) = self.slot_run(l) else {
                        continue;
                    };
                    match slot_offset(l.vt(), path) {
                        Some(at) if at < count => put(first + at, lit),
                        _ => {}
                    }
                }
            }
            // The checks on each copy of a repeated container.
            for (_, l) in &nb.fields {
                let l = l.get(recs);
                let vt = l.vt();
                let Encoding::Array(e) = &vt.enc else {
                    continue;
                };
                let Encoding::Aggregate(agg) = &e.elem.enc else {
                    continue;
                };
                let Some((first, count)) = self.slot_run(l) else {
                    continue;
                };
                let per = slot_count(&e.elem).max(1);
                for r in &agg.checks {
                    for (_, path, lit) in constants(&r.criteria, recs) {
                        let Some(at) = slot_offset(&e.elem, path) else {
                            continue;
                        };
                        for i in 0..count / per {
                            put(first + i * per + at, lit);
                        }
                    }
                }
            }
            // The values it fixes, which no field holds.
            for (l, lit) in &nb.fixed.0 {
                if let Some((first, 1)) = self.slot_run(l.get(recs)) {
                    put(first, lit);
                }
            }
        }
        // The values each node fixes, with the criterion that fixes each,
        // to check against one the program sets.
        let mut fixed_checks = Vec::with_capacity(self.nodes.len());
        let mut fixed_by_assignment = Vec::with_capacity(self.nodes.len());
        let mut fixed_by_restriction = Vec::with_capacity(self.nodes.len());
        for n in &self.nodes {
            let nb = n.node.get(recs);
            // Each fixing criterion, with the container it is of and
            // whether it is in CommandMetaData (incomplete 7).
            let mut whose: Vec<(&str, &Shared<crate::model::Criterion>, bool)> =
                Vec::new();
            let chain = n.node.chain(recs);
            for (m, own) in
                chain.iter().map(|m| (m, false)).chain([(&n.node, true)])
            {
                let mb = m.get(recs);
                let terms = if own { &nb.own_criteria } else { &mb.criteria };
                for t in terms {
                    if let crate::model::Term::Criterion(c) = t {
                        whose.push((
                            mb.key.as_str(),
                            c,
                            mb.in_command_metadata,
                        ));
                    }
                    // An assignment to every part of an argument, whose
                    // comparisons fix it together.
                    if let crate::model::Term::AllOf(a) = t {
                        let parts = &a.get(recs).terms;
                        let assigned = parts.iter().all(|p| {
                            matches!(p, crate::model::Term::Criterion(c)
                                if self.all_assignment_criteria
                                    .contains(&c.index()))
                        });
                        for p in parts.iter().filter(|_| assigned) {
                            if let crate::model::Term::Criterion(c) = p {
                                whose.push((
                                    mb.key.as_str(),
                                    c,
                                    mb.in_command_metadata,
                                ));
                            }
                        }
                    }
                }
            }
            let items = crate::model::walk(&n.node.all_items(recs), true, recs);
            for it in &items {
                if let crate::model::Item::Require(r) = it {
                    for t in r.criteria.iter().filter(|_| r.fixes) {
                        if let crate::model::Term::Criterion(c) = t {
                            whose.push((
                                r.container.as_str(),
                                c,
                                r.in_command_metadata,
                            ));
                        }
                        // An assignment to every part of an argument.
                        if let crate::model::Term::AllOf(a) = t {
                            for p in &a.get(recs).terms {
                                if let crate::model::Term::Criterion(c) = p {
                                    whose.push((
                                        r.container.as_str(),
                                        c,
                                        r.in_command_metadata,
                                    ));
                                }
                            }
                        }
                    }
                }
            }
            // A slot a field reads is that field's, not the fixed copy's.
            let read: Vec<(usize, usize)> = nb
                .fields
                .iter()
                .filter_map(|(_, f)| self.slot_run(f.get(recs)))
                .collect();
            let mut checks = Vec::new();
            let mut by_assignment = Vec::new();
            let mut by_restriction = Vec::new();
            for (l, lit) in &nb.fixed.0 {
                let Some((first, count)) = self.slot_run(l.get(recs)) else {
                    continue;
                };
                // Each slot checked, with the criterion that fixes it and
                // the value: the whole value's one slot; or, for an array
                // or aggregate that an assignment to every part of it
                // fixes, each part's slot, with its comparison.
                let mut fixing = Vec::new();
                let parts = matches!(lit, Lit::Array(_) | Lit::Aggregate(_));
                if count == 1 && !parts {
                    if let Some(w) =
                        whose.iter().find(|(_, c, _)| c.get(recs).local.same(l))
                    {
                        fixing.push((first, w, lit));
                    }
                } else {
                    for w in &whose {
                        let c = w.1.get(recs);
                        let (false, Some(value)) =
                            (c.path.is_empty(), c.value.as_ref())
                        else {
                            continue;
                        };
                        if !c.local.same(l) {
                            continue;
                        }
                        let vt = l.get(recs).vt();
                        match slot_offset(vt, &c.path) {
                            Some(at) if at < count => {
                                fixing.push((first + at, w, value));
                            }
                            _ => {}
                        }
                    }
                }
                for (slot, (container, cs, in_commands), lit) in fixing {
                    if read.iter().any(|&(f, k)| (f..f + k).contains(&slot)) {
                        continue;
                    }
                    let c = cs.get(recs);
                    self.plan.register(container);
                    let id = self.plan.register_mismatch(container, &c.text);
                    let mut v = self.slot_templates[slot].clone();
                    interp::lit_assign(&mut v, &self.slot_types[slot], lit);
                    checks.push((slot, v, id));
                    by_assignment
                        .push(self.assignment_criteria.contains(&cs.index()));
                    // A RestrictionCriteria in CommandMetaData is an assertion
                    // whose values the system finds, as the Element
                    // Description says, so it is filled in under every
                    // reading; only telemetry's is left to restriction-encode.
                    by_restriction.push(
                        !self.all_assignment_criteria.contains(&cs.index())
                            && !*in_commands,
                    );
                }
            }
            fixed_checks.push(checks);
            fixed_by_assignment.push(by_assignment);
            fixed_by_restriction.push(by_restriction);
        }
        self.fixed_checks = fixed_checks;
        self.fixed_by_assignment = fixed_by_assignment;
        self.fixed_by_restriction = fixed_by_restriction;
        // The packet lengths and checksums of each node.
        self.computed_slots = self
            .nodes
            .iter()
            .map(|n| {
                let all = n.node.all_items(recs);
                crate::model::walk(&all, true, recs)
                    .iter()
                    .filter_map(|it| match it {
                        crate::model::Item::Value(v) => Some(v.local.get(recs)),
                        _ => None,
                    })
                    .filter(|l| l.computed())
                    .filter_map(|l| match self.slot_run(l) {
                        Some((slot, 1)) => Some((slot, l.id)),
                        _ => None,
                    })
                    .collect()
            })
            .collect();
        // The bytes of those too wide for 64 bits, which the C interface
        // gives.
        self.required_wide = out
            .iter()
            .filter_map(|(k, v)| {
                let b = match to_datum(v) {
                    Datum::Int(i) if i64::try_from(i).is_err() => {
                        i.to_le_bytes().to_vec()
                    }
                    Datum::Big(w) => w.to_le_bytes().to_vec(),
                    Datum::UInt(u) => crate::dynxtce::wide::from_u128(u)
                        .to_le_bytes()
                        .to_vec(),
                    _ => return None,
                };
                Some((*k, b))
            })
            .collect();
        self.required = out;
    }

    /// Gives the value a slot of a node must hold: the constant an
    /// argument assignment or an `==` restriction criterion gives it,
    /// whether the codec writes that value or checks it. Values are as
    /// [`Store::get`] gives them.
    ///
    /// # Arguments
    ///
    /// * `node` - The container or meta-command.
    /// * `slot` - The slot.
    ///
    /// # Returns
    ///
    /// The value, or `None` if nothing fixes it, or the node or slot is
    /// another mission's.
    pub fn required(&self, node: NodeId, slot: SlotId) -> Option<Datum<'_>> {
        if node.mission != self.id || slot.mission != self.id {
            return None;
        }
        self.required.get(&(node.index, slot.index)).map(to_datum)
    }

    /// Gives the little-endian bytes of the value a slot of a node must
    /// hold, when it is an integer too wide for 64 bits, as
    /// [`Mission::required`] gives it: for interfaces, such as C's, that
    /// give such integers as bytes.
    ///
    /// # Arguments
    ///
    /// * `node` - The container or meta-command.
    /// * `slot` - The slot.
    ///
    /// # Returns
    ///
    /// The bytes, or `None` if the value isn't so wide or there is none.
    pub fn required_wide(&self, node: NodeId, slot: SlotId) -> Option<&[u8]> {
        if node.mission != self.id || slot.mission != self.id {
            return None;
        }
        self.required_wide
            .get(&(node.index, slot.index))
            .map(Vec::as_slice)
    }

    /// Gives where a field keeps its whole value, if it has no slots or
    /// is a second copy of a value in its packet.
    ///
    /// # Arguments
    ///
    /// * `l` - The field's Local.
    ///
    /// # Returns
    ///
    /// Its place in the list of whole values, or `None` if its value is
    /// spread over its slots.
    fn whole_of(&self, l: &Local) -> Option<usize> {
        self.whole_by_id.get(&l.id).copied()
    }

    /// Finds, for each container and meta-command, the parameters that
    /// conditions read from the current value table (CVT) and that a
    /// packet of it holds more than once: which copy the table records is
    /// `instance-zero`'s point (contradictory 28; `docs/cvt-design.rst`,
    /// O1). Under `reject`, a commit of a packet that holds two copies is
    /// refused, as [`Store::commit`] refuses it; under
    /// `first-in-packet` the first copy is recorded, as a [`Store`]
    /// records it; under `last` each copy is, so that the last is the
    /// entry's value. A packet that holds such a parameter in an entry
    /// with slots of its own, such as a repeated one, or of another shape
    /// than the parameter's, is refused under every reading: recording
    /// its values is not yet supported; and so is one that holds it more
    /// than twice under `last` where the table keeps earlier values of it.
    pub(crate) fn find_held_twice(&mut self) {
        let recs = &self.model.recs;
        let keys: std::collections::HashSet<&str> = self
            .model
            .table_reads
            .iter()
            .map(|t| t.local.get(recs).key.as_str())
            .collect();
        let zero = self.resolve.get("instance-zero");
        let mut out = vec![None; self.nodes.len()];
        let mut copies = vec![Vec::new(); self.nodes.len()];
        for (i, n) in self.nodes.iter().enumerate() {
            if keys.is_empty() {
                break;
            }
            // Each such parameter's slots, whether its copies can all
            // be recorded in them, and its copies' Locals, in order.
            let mut held: Vec<Held<'_>> = Vec::new();
            for (_, f) in &n.node.get(recs).fields {
                let l = f.get(recs);
                if !keys.contains(l.key.as_str()) {
                    continue;
                }
                // The parameter's slots, whatever the copy's shape.
                let own = self.owner_slots.get(l.key.as_str()).copied();
                let i = match held.iter().position(|h| h.0 == l.key) {
                    Some(i) => i,
                    None => {
                        held.push((&l.key, own, Vec::new(), Vec::new()));
                        held.len() - 1
                    }
                };
                let h = &mut held[i];
                // The copy instance 0 is fills the parameter's slots;
                // another of the same shape, kept whole, can be copied
                // into them.
                let holds = self.whole_of(l).is_none()
                    && self.param_run(l) == own
                    && matches!(
                        self.field_run(l),
                        Some(Run::Slots(f, c)) if Some((f, c)) == own
                    );
                let whole = own.is_some_and(|(_, c)| {
                    slot_count(l.vt()) == c
                        && !self.entry_by_id.contains_key(&l.id)
                        && !self.views.contains_key(&l.id)
                });
                h.2.push((holds, whole));
                h.3.push((l.id, l.vt().clone()));
            }
            for (_, own, kinds, ids) in held {
                let Some((first, count)) = own else {
                    continue;
                };
                // Instance 0, which holds the slots, is the last copy
                // under instance-zero:last and the first otherwise.
                let zeroth = match zero {
                    "last" => kinds.len() - 1,
                    _ => 0,
                };
                let fits = kinds.iter().enumerate().all(|(j, &(h, w))| {
                    if j == zeroth {
                        h
                    } else {
                        w
                    }
                });
                if !fits {
                    out[i] = Some((first, true));
                    break;
                }
                if ids.len() < 2 {
                    continue;
                }
                // The table's ring of earlier values records the first
                // copy before the last; one between them, which the
                // scratch doesn't keep, it can't record yet.
                let ringed = self.ring_depth[first..first + count]
                    .iter()
                    .any(|&d| d > 0);
                if zero == "last" && ringed && ids.len() > 2 {
                    out[i] = Some((first, true));
                    break;
                }
                // Under first-in-packet the store records the first copy,
                // and under reject a packet that holds two is refused
                // when it is committed, as the store refuses it.
                if zero == "last" {
                    copies[i].push(LastCopies {
                        first,
                        count,
                        copies: ids,
                    });
                }
            }
        }
        self.held_twice = Arc::new(out);
        self.last_copies = copies;
    }

    /// Gives where a field's value is among the slots: a run of them, as
    /// [`Mission::slot_run`] gives it, or, for an array entry that holds
    /// part of its argument, the argument's slots of its elements.
    ///
    /// # Arguments
    ///
    /// * `l` - The field's Local.
    ///
    /// # Returns
    ///
    /// Where it is; `None` if the field has no slots.
    fn field_run(&self, l: &Local) -> Option<Run<'_>> {
        match self.views.get(&l.id) {
            Some(v) => Some(Run::View(v)),
            None => self.slot_run(l).map(|(f, n)| Run::Slots(f, n)),
        }
    }

    /// Gives the slots a field's value is spread over.
    ///
    /// # Arguments
    ///
    /// * `l` - The field's Local.
    ///
    /// # Returns
    ///
    /// The first slot and how many: the entry's own, if it has them, or
    /// its parameter's or argument's; `None` if the field has no slots, or
    /// its type has other slots than its parameter's or argument's and
    /// the entry has none of its own.
    pub(crate) fn slot_run(&self, l: &Local) -> Option<(usize, usize)> {
        if let Some(&e) = self.entry_by_id.get(&l.id) {
            let s = self.entries[e].slots.as_ref().ok()?;
            return Some((*s.first()?, s.len()));
        }
        self.param_run(l)
    }

    /// Gives the slots of a field's parameter or argument, where they are
    /// of the field's shape.
    ///
    /// # Arguments
    ///
    /// * `l` - The field's Local.
    ///
    /// # Returns
    ///
    /// The first slot and how many; `None` if the parameter or argument
    /// has no slots, or slots of another shape than the field's.
    fn param_run(&self, l: &Local) -> Option<(usize, usize)> {
        let &(first, count) = self.owner_slots.get(l.key.as_str())?;
        (slot_count(l.vt()) == count).then_some((first, count))
    }

    /// Makes an alarm monitor with no samples, for
    /// [`Mission::monitor_alarms`].
    ///
    /// # Returns
    ///
    /// The monitor.
    pub fn monitor(&self) -> Monitor {
        self.monitored.monitor(self.id)
    }

    /// Evaluates the ValidityCondition of each field of the packet last
    /// unpacked into a scratch whose parameter has one.
    ///
    /// # Arguments
    ///
    /// * `scratch` - What unpacking gave.
    /// * `f`       - Called with the XTCE name of each such field (as the
    ///               document gives it, not generated code's identifier),
    ///               in order, and whether its condition holds: `None`
    ///               when the field or a value the condition reads is
    ///               absent, or when the condition can't be evaluated (see
    ///               Errors). Nothing is called if the last unpacking
    ///               failed.
    ///
    /// # Errors
    ///
    /// Foreign, if the scratch is another mission's; Packet, with the
    /// error `CriterionFailed` naming the field and the algorithm, when a
    /// custom algorithm in a field's condition, or in the condition of a
    /// field it withholds, reports that it can't say whether its criterion
    /// holds: that field is given `None`, and the others are still
    /// evaluated and given, the error naming the first.
    pub fn validity(
        &self,
        scratch: &Scratch,
        mut f: impl FnMut(&str, Option<bool>),
    ) -> Result<(), RunError> {
        if scratch.mission != self.id {
            return Err(RunError::Foreign);
        }
        if let Some(i) = scratch.last {
            let n = &self.nodes[i].node;
            alarms::validity(
                n.get(self.plan.recs()),
                &self.hooked(&scratch.work.vals),
                &mut f,
            )
            .map_err(|e| self.fault_error(e))?;
        }
        Ok(())
    }

    /// Judges the ValidityCondition of each field of the packet last
    /// unpacked into a scratch whose parameter has one, as
    /// [`Mission::validity`] evaluates them, and keeps the outcome in the
    /// scratch for each of the field's slots, for [`Cvt::commit`] to
    /// record: `Valid` where the condition holds, `Invalid` where it
    /// doesn't, and `Unjudged` where a value it reads is absent or the
    /// field has none. Nothing is judged if the last unpacking failed.
    ///
    /// [`Cvt::commit`]: crate::dynxtce::Cvt::commit
    ///
    /// # Arguments
    ///
    /// * `scratch` - What unpacking gave.
    ///
    /// # Errors
    ///
    /// Foreign, if the scratch is another mission's; Packet, as
    /// [`Mission::validity`] says, when a custom algorithm in a condition
    /// can't say whether it holds: that field is `Unjudged`.
    pub fn judge(&self, scratch: &mut Scratch) -> Result<(), RunError> {
        if scratch.mission != self.id {
            return Err(RunError::Foreign);
        }
        let Some(i) = scratch.last else {
            return Ok(());
        };
        let n = &self.nodes[i].node;
        let Scratch { work, judged, .. } = scratch;
        alarms::validity_each(
            n.get(self.plan.recs()),
            &self.hooked(&work.vals),
            &mut |l, holds| {
                let v = match holds {
                    Some(true) => Validity::Valid,
                    Some(false) => Validity::Invalid,
                    None => Validity::Unjudged,
                };
                match self.field_run(l) {
                    Some(Run::Slots(first, count)) => {
                        judged[first..first + count].fill(v);
                    }
                    Some(Run::View(view)) => {
                        for &f in &view.elems {
                            judged[f..f + view.each].fill(v);
                        }
                    }
                    None => {}
                }
            },
        )
        .map_err(|e| self.fault_error(e))?;
        Ok(())
    }

    /// Gives the units of a slot's value: the Units of the UnitSet of the
    /// slot's type -- for a parameter or argument, its type's; for a
    /// member or element of one, the member's or element's type's -- in
    /// document order, inherited from the type's base type where the type
    /// gives none of its own, and with the defaults the XTCE schemas give
    /// a Unit's attributes left out: power 1, factor `"1"` and form
    /// calibrated. The Units are resolved when the mission is read, so
    /// asking allocates nothing.
    ///
    /// # Arguments
    ///
    /// * `slot` - The slot's handle, such as [`Mission::parameter`]
    ///            gives, which must be this mission's.
    ///
    /// # Returns
    ///
    /// The Units; empty where the type has no UnitSet, or its kind has
    /// none (a time, whose Encoding's `units` this doesn't give).
    ///
    /// # Panics
    ///
    /// If the handle is another mission's.
    pub fn units(&self, slot: SlotId) -> &[Unit] {
        assert_eq!(slot.mission, self.id, "a SlotId of another mission");
        &self.types[self.slot_type_index[slot.index]].units
    }

    /// Evaluates the alarms of the values of the packet last unpacked into
    /// a scratch, on that packet alone: change ranges, minViolations and
    /// minConformance count only it (see [`Mission::monitor_alarms`]).
    /// Each field, member and element with an alarm gives one: a value in
    /// no array always one, an array's elements one each for those
    /// decoded, and none when the array is absent. A value whose
    /// parameter's ValidityCondition doesn't hold has no level, except
    /// under `--resolve-open validity-effect:mark-only`.
    ///
    /// # Arguments
    ///
    /// * `scratch` - What unpacking gave.
    /// * `f`       - Called for each in order with the value's name from
    ///               XTCE names, `[]` where each index goes (such as
    ///               `Grid[][]` or `Recs[].Temp`); its indices, as XTCE
    ///               numbers them, one for each `[]` (see
    ///               [`crate::packet::write_alarm_name`] for the name with
    ///               them in place); and its level, `None` when the value
    ///               is absent or not valid. Nothing is called if the last
    ///               unpacking failed.
    ///
    /// # Errors
    ///
    /// Foreign, if the scratch is another mission's; Packet, naming the
    /// first value that can't be judged, when a custom algorithm fails. A
    /// value whose custom alarm algorithm's function gives no level
    /// (`AlarmFailed`) or one above 5, severe (`AlarmLevel`), or one of
    /// whose criteria (an alarm context's or condition's, or a
    /// ValidityCondition) has a custom algorithm that can't say whether
    /// it holds (`CriterionFailed`), is given to `f` with no level, and
    /// the error, naming the value and the algorithm, is returned once
    /// the others are judged and given; a custom alarm whose function
    /// isn't set gives level 0, normal.
    pub fn alarms(
        &self,
        scratch: &Scratch,
        mut f: impl FnMut(&str, &[u32], Option<AlarmLevel>),
    ) -> Result<(), RunError> {
        if scratch.mission != self.id {
            return Err(RunError::Foreign);
        }
        if let Some(i) = scratch.last {
            let n = &self.nodes[i].node;
            // Without a monitor, no change range is judged; a custom
            // algorithm may fail.
            alarms::levels(
                n.get(self.plan.recs()),
                &self.hooked(&scratch.work.vals),
                None,
                false,
                &mut f,
            )
            .map_err(|e| self.fault_error(e))?;
        }
        Ok(())
    }

    /// Gives values that a scratch or store holds, to be read with the
    /// functions the application has supplied for the mission's
    /// algorithms as they are at the time of the call: those given by
    /// [`Mission::set_algorithm`] after the scratch or store last decoded
    /// or encoded too, which it hasn't taken.
    ///
    /// # Arguments
    ///
    /// * `vals` - The values.
    ///
    /// # Returns
    ///
    /// The values, with the mission's functions.
    fn hooked<'a>(&'a self, vals: &'a Values) -> Hooked<'a> {
        Hooked {
            base: vals,
            hooks: self.plan.hooks(),
        }
    }

    /// Gives the error of a value whose alarm level or validity can't be
    /// given, naming the value and any custom algorithm that failed.
    ///
    /// # Arguments
    ///
    /// * `e` - Why it can't be given.
    ///
    /// # Returns
    ///
    /// The error.
    fn fault_error(&self, e: alarms::Fault<'_>) -> RunError {
        RunError::Packet(CodecError {
            error: e.error,
            field: self.plan.name_id(e.name),
            detail: e.hook.map_or(interp::NO_DETAIL, |h| self.plan.hook_id(h)),
        })
    }

    /// Evaluates the alarms of the values of the packet last unpacked into
    /// a scratch, as [`Mission::alarms`] does but counting the earlier
    /// samples an alarm monitor keeps, and recording this one there: each
    /// member and element has its own. A sample whose ValidityCondition
    /// doesn't hold is neither counted nor recorded, except under
    /// `--resolve-open validity-effect:mark-only`, nor is an element not
    /// decoded. Under `--resolve-open change-too-few:no-level`, a sample a
    /// change range has too few samples before to judge has no level
    /// (`None`): it is recorded, but not counted. Under `--resolve-open
    /// percent-change-baseline-zero:error`, a sample whose change range's
    /// change is a percentage of a sample of 0 has no level either: it is
    /// recorded, but not counted (see Errors).
    ///
    /// # Arguments
    ///
    /// * `scratch` - What unpacking gave.
    /// * `monitor` - The alarm monitor.
    /// * `t`       - The packet's time, in seconds, for change ranges.
    /// * `f`       - Called as [`Mission::alarms`] calls it.
    ///
    /// # Errors
    ///
    /// Foreign, if the scratch or monitor is another mission's; Packet,
    /// with the error `PercentOfZero` naming the value, when a change
    /// range's change is a percentage of an earlier sample of 0, which
    /// can't be judged under `--resolve-open
    /// percent-change-baseline-zero:error`. That value is given to `f`
    /// with no level; its sample is recorded but not counted toward
    /// minViolations; and the packet's other values are still judged and
    /// given to `f` with their levels; and as [`Mission::alarms`] says,
    /// when a custom algorithm fails, the sample then neither recorded
    /// nor counted. When more than one value can't be judged, the error
    /// names the first.
    pub fn monitor_alarms(
        &self,
        scratch: &Scratch,
        monitor: &mut Monitor,
        t: f64,
        mut f: impl FnMut(&str, &[u32], Option<AlarmLevel>),
    ) -> Result<(), RunError> {
        if scratch.mission != self.id || monitor.mission != self.id {
            return Err(RunError::Foreign);
        }
        if let Some(i) = scratch.last {
            let n = &self.nodes[i].node;
            let m = Some((monitor, &self.monitored, t));
            let got = alarms::levels(
                n.get(self.plan.recs()),
                &self.hooked(&scratch.work.vals),
                m,
                false,
                &mut f,
            );
            got.map_err(|e| self.fault_error(e))?;
        }
        Ok(())
    }

    /// Evaluates the alarms of the values the program has set in a store
    /// for a container or meta-command, as `--resolve-open
    /// command-alarm-check:on-set` reads XTCE: the alarm of a value of a
    /// parameter type a CommandMetaData defines is checked each time the
    /// value is set, as a decoded value's is when it arrives (undefined
    /// 153). Only such values are given, on these values alone: change
    /// ranges, minViolations and minConformance count only them, as
    /// [`Mission::alarms`] counts a packet. Each is given as
    /// [`Mission::alarms`] gives a decoded one: one for a value in no
    /// array, `None` when it isn't set, and one for each element set of
    /// an array.
    ///
    /// # Arguments
    ///
    /// * `node`   - The container or meta-command.
    /// * `values` - The values set.
    /// * `f`      - Called as [`Mission::alarms`] calls it.
    ///
    /// # Errors
    ///
    /// Unsupported, under any other reading of `command-alarm-check`,
    /// with a reason naming the reading in force and `on-set`, or if the
    /// node can't be packed; Packet, with the error `BadSize`, if a value
    /// set is of another shape than its field; Foreign, for another
    /// mission's node or store.
    pub fn set_alarms(
        &self,
        node: NodeId,
        values: &Store,
        mut f: impl FnMut(&str, &[u32], Option<AlarmLevel>),
    ) -> Result<(), RunError> {
        if node.mission != self.id || values.mission != self.id {
            return Err(RunError::Foreign);
        }
        if let Some(w) = self.set_alarms_refused {
            return Err(RunError::Unsupported(w));
        }
        if let Some(w) = self.unsupported_reason(node, true) {
            return Err(RunError::Unsupported(w));
        }
        let n = &self.nodes[node.index].node;
        let mut ws = values.work.lock().unwrap_or_else(|e| e.into_inner());
        self.gather_fields(n, values, &mut ws, &[])?;
        // Without a monitor, no change range is judged; a custom
        // algorithm may fail.
        alarms::levels(
            n.get(self.plan.recs()),
            &self.hooked(&ws.vals),
            None,
            true,
            &mut f,
        )
        .map_err(|e| self.fault_error(e))
    }

    /// Evaluates the MathAlgorithms and CustomAlgorithms the packet last
    /// unpacked into a scratch triggers, from its values.
    ///
    /// # Arguments
    ///
    /// * `scratch` - What unpacking gave.
    /// * `f`       - Called with each output parameter's XTCE name (as
    ///               the document gives it, not generated code's
    ///               identifier) and value: `Absent` when an input is
    ///               absent, or a custom algorithm's function isn't set
    ///               or gives none, or, under `--resolve-open
    ///               withheld-input:skip`, an input is withheld (see
    ///               `validity-effect:withhold`), or whether an input is
    ///               withheld can't be said (see Errors); a value of the
    ///               output parameter's type, or `Failed`, under
    ///               `--resolve-open algorithm-output:typed`. Nothing is
    ///               called if the last unpacking failed.
    ///
    /// # Errors
    ///
    /// Foreign, if the scratch is another mission's; Packet, with the
    /// error `CriterionFailed` naming the output and the algorithm, when,
    /// under `--resolve-open validity-effect:withhold`, a custom algorithm
    /// in the ValidityCondition of a value an algorithm reads reports that
    /// it can't say whether its criterion holds: that output is given as
    /// `Absent`, and the others are still given, the error naming the
    /// first.
    pub fn derived(
        &self,
        scratch: &Scratch,
        mut f: impl FnMut(&str, Derived<'_>),
    ) -> Result<(), RunError> {
        if scratch.mission != self.id {
            return Err(RunError::Foreign);
        }
        if let Some(i) = scratch.last {
            let n = &self.nodes[i].node;
            alarms::outputs(
                n.get(self.plan.recs()),
                &self.hooked(&scratch.work.vals),
                &scratch.outputs,
                &mut f,
            )
            .map_err(|e| self.fault_error(e))?;
        }
        Ok(())
    }

    /// Gathers the current values of a container's or meta-command's
    /// fields from a store into a workspace, as packing starts by doing.
    ///
    /// # Arguments
    ///
    /// * `n`      - The container or meta-command.
    /// * `values` - The current values.
    /// * `ws`     - The workspace, the store's own, locked.
    /// * `waived` - The criteria packing waives, as
    ///              [`Mission::step_waivers`] gives them; none for
    ///              anything but packing.
    ///
    /// # Errors
    ///
    /// Packet, with the error `BadSize`, if a value set is of another
    /// shape than its field.
    fn gather_fields(
        &self,
        n: &Shared<Node>,
        values: &Store,
        ws: &mut Workspace,
        waived: &[interp::Waiver],
    ) -> Result<(), RunError> {
        ws.vals.clear();
        ws.vals.set_waived(waived);
        ws.given.fill(false);
        ws.slot.fill(usize::MAX);
        ws.skip_raw_range = values.rules.skip_raw_range;
        let nb = n.get(self.plan.recs());
        // The fields, and the values a waived assignment would have fixed,
        // which are no fields of the packet: the program sets them.
        let lifted = nb.fixed.0.iter().map(|(l, _)| l).filter(|l| {
            let id = l.get(self.plan.recs()).id;
            waived.iter().any(|w| w.local == id)
        });
        for l in nb.fields.iter().map(|(_, l)| l).chain(lifted) {
            let l = l.get(self.plan.recs());
            let vt = l.vt();
            if let Some(w) = self.whole_of(l) {
                // A field with no slots, from its whole value.
                if let Some(v) = values.wholes.val(w as i64) {
                    let mut x = ws.vals.take(l.id);
                    assign(&mut x, v);
                    ws.vals.put(l.id, x);
                }
                continue;
            }
            let Some(run) = self.field_run(l) else {
                continue;
            };
            ws.slot[l.id as usize] = run.first();
            let mut x = ws.vals.take(l.id);
            let got = match run {
                Run::Slots(first, _) => {
                    let mut at = first;
                    gather(vt, &mut x, values, &mut at)
                }
                Run::View(v) => gather_view(vt, v, &mut x, values),
            };
            match got {
                Gathered::Whole => {
                    ws.vals.put(l.id, x);
                    // One the program set, not one unpacking filled.
                    ws.given[l.id as usize] = run.any(&values.program_set);
                }
                Gathered::Missing => ws.vals.restore(l.id, x),
                Gathered::BadShape => {
                    ws.vals.restore(l.id, x);
                    return Err(RunError::Packet(CodecError {
                        error: PacketError::BadSize { field: "field" },
                        field: self.plan.name_id(&l.name),
                        detail: interp::NO_DETAIL,
                    }));
                }
            }
        }
        Ok(())
    }

    /// Packs a packet of a concrete container or meta-command from the
    /// current values of its slots. What XTCE fixes -- restriction
    /// criteria, argument assignments, fixed values, length fields and
    /// checksums -- the codec writes.
    ///
    /// # Arguments
    ///
    /// * `node`   - The container or meta-command.
    /// * `values` - The current values.
    /// * `out`    - The buffer the bytes go to.
    ///
    /// # Returns
    ///
    /// The bytes.
    ///
    /// # Errors
    ///
    /// Packet, if a value is missing or doesn't fit, or the criteria
    /// don't hold; Unsupported, if the node is abstract or of a kind the
    /// codec doesn't run yet; Foreign, for another mission's node or
    /// store.
    pub fn pack<'b>(
        &self,
        node: NodeId,
        values: &Store,
        out: &'b mut Buffer,
    ) -> Result<&'b [u8], RunError> {
        self.pack_waiving(node, values, None, out, &[])
    }

    /// Packs a packet as [`Mission::pack`] does, reading each value a
    /// condition of it reads that the packet doesn't carry, such as a
    /// command container entry's IncludeCondition on a parameter, from a
    /// current value table (CVT), as [`Mission::unpack_with`] does.
    ///
    /// # Arguments
    ///
    /// * `node`   - The container or meta-command.
    /// * `values` - The current values of its fields.
    /// * `cvt`    - The table, read through a guard held for the call.
    /// * `out`    - The buffer the bytes go to.
    ///
    /// # Returns
    ///
    /// The bytes.
    ///
    /// # Errors
    ///
    /// As [`Mission::pack`]'s; Foreign for a table of another mission;
    /// Packet, with NoValueYet naming the parameter, if a condition reads
    /// a value the table has none of yet, under `--resolve-open
    /// no-value-yet-decode:packet-error` (undefined 129).
    pub fn pack_with<'b>(
        &self,
        node: NodeId,
        values: &Store,
        cvt: &impl CvtLook,
        out: &'b mut Buffer,
    ) -> Result<&'b [u8], RunError> {
        self.pack_waiving(node, values, Some(cvt), out, &[])
    }

    /// Packs a packet as [`Mission::pack`] does, but for the criteria it
    /// waives: the ArgumentAssignments whose arguments a block's step
    /// gives values of its own, under `--resolve-open
    /// block-step-override:step` (undefined 60), whose values are sent as
    /// the program set them.
    ///
    /// # Arguments
    ///
    /// * `node`   - The container or meta-command.
    /// * `values` - The current values.
    /// * `table`  - The values of the current value table its conditions
    ///              read, if given; without one, a packet that reads it
    ///              is refused.
    /// * `out`    - The buffer the bytes go to.
    /// * `waived` - The waived criteria, as [`Mission::step_waivers`]
    ///              gives them.
    ///
    /// # Returns
    ///
    /// The bytes.
    ///
    /// # Errors
    ///
    /// As [`Mission::pack`]'s.
    pub(crate) fn pack_waiving<'b>(
        &self,
        node: NodeId,
        values: &Store,
        table: Option<&dyn CvtLook>,
        out: &'b mut Buffer,
        waived: &[interp::Waiver],
    ) -> Result<&'b [u8], RunError> {
        if node.mission != self.id || values.mission != self.id {
            return Err(RunError::Foreign);
        }
        if let Some(w) = self.unsupported_reason(node, true) {
            return Err(RunError::Unsupported(w));
        }
        let mut ws = values.work.lock().unwrap_or_else(|e| e.into_inner());
        let got = self.pack_fed(node, values, table, &mut ws, out, waived);
        ws.fed = false;
        got
    }

    /// Packs a packet, for [`Mission::pack_waiving`], copying in the
    /// values its conditions read from a current value table once its
    /// fields' values are gathered.
    ///
    /// # Arguments
    ///
    /// * `node`   - The container or meta-command.
    /// * `values` - The current values of its fields.
    /// * `table`  - The values of the current value table, if given.
    /// * `ws`     - The store's workspace, locked.
    /// * `out`    - The buffer the bytes go to.
    /// * `waived` - The waived criteria.
    ///
    /// # Returns
    ///
    /// The bytes.
    ///
    /// # Errors
    ///
    /// As [`Mission::pack_with`]'s.
    fn pack_fed<'b>(
        &self,
        node: NodeId,
        values: &Store,
        table: Option<&dyn CvtLook>,
        ws: &mut Workspace,
        out: &'b mut Buffer,
        waived: &[interp::Waiver],
    ) -> Result<&'b [u8], RunError> {
        let n = &self.nodes[node.index].node;
        self.gather_fields(n, values, ws, waived)?;
        // Gathering makes every other value absent.
        self.feed(node, false, table, ws)?;
        self.check_assigned_elements(n, ws)?;
        self.check_fixed(node.index, values, &ws.vals, waived)?;
        self.check_entries(node.index, n, values, ws)?;
        let bytes = match interp::encode(n, &self.plan, ws, out) {
            Ok(b) => b,
            Err(e) => return Err(self.codec_error(e, ws)),
        };
        self.check_worked_out(n, values, ws)?;
        self.check_computed(node.index, n, values, ws, bytes)?;
        Ok(bytes)
    }

    /// Checks, before packing a command, that each array argument whose
    /// size is known only when the command is sent holds every element an
    /// ArgumentAssignment gives a value, under `--resolve-open
    /// assignment-variable-element:refuse-if-short` (undefined 175); the
    /// assignment's criterion then checks the element's value.
    ///
    /// # Arguments
    ///
    /// * `n`  - The command's node.
    /// * `ws` - The workspace, its values gathered.
    ///
    /// # Errors
    ///
    /// Packet, with ShortArray naming the array, the element's place and
    /// the elements the array has, for one too short.
    fn check_assigned_elements(
        &self,
        n: &Shared<Node>,
        ws: &Workspace,
    ) -> Result<(), RunError> {
        let recs = self.plan.recs();
        for (lc, at) in &n.get(recs).assigned_elements {
            let l = lc.get(recs);
            let size = match ws.vals.val(l.id) {
                Some(Val::Arr(_, used)) => *used,
                _ => 0,
            };
            if *at >= size {
                return Err(RunError::Packet(CodecError {
                    error: PacketError::ShortArray {
                        field: "field",
                        index: *at,
                        size,
                    },
                    field: self.plan.name_id(&l.name),
                    detail: interp::NO_DETAIL,
                }));
            }
        }
        Ok(())
    }

    /// Gives the error of a decoding or encoding that failed: a RawInput
    /// about an algorithm input refused, if that stopped it, a Requires
    /// about the value a criterion read, if one failed, else the codec's,
    /// a NoValueYet naming the slot of the value the current value table
    /// had none of.
    ///
    /// # Arguments
    ///
    /// * `e`  - The codec's error.
    /// * `ws` - The workspace it ran in, which holds what failed.
    ///
    /// # Returns
    ///
    /// The error.
    fn codec_error(&self, e: CodecError, ws: &Workspace) -> RunError {
        // A criterion's custom algorithm that can't say is named by the
        // note its failure left.
        if let (PacketError::CriterionFailed { .. }, Some(h)) =
            (&e.error, ws.vals.failed_hook())
        {
            return RunError::Packet(CodecError {
                detail: self.plan.hook_id(h),
                ..e
            });
        }
        if let (PacketError::NoValueYet { .. }, Some(id)) =
            (&e.error, ws.vals.unset_read())
        {
            if let Some(t) = self.table_slots.iter().find(|t| t.id == id) {
                return RunError::Packet(CodecError {
                    detail: t.name,
                    ..e
                });
            }
        }
        // An input refused, if that is what stopped packing: one whose
        // refusal something else swallowed, such as an alarm, isn't.
        if let Some(r) = ws.vals.refused().filter(|r| r.why == e.error) {
            if let Some(x) = self.raw_input_error(r) {
                return x;
            }
        }
        let (PacketError::Mismatch { .. }, Some(f)) = (&e.error, ws.fault)
        else {
            return RunError::Packet(e);
        };
        let Some((node, l)) = self.field_node(f.field) else {
            return RunError::Packet(e);
        };
        let first = match self.whole_of(l) {
            Some(_) => None,
            None => self.slot_run(l).map(|r| r.0),
        };
        RunError::Requires {
            place: self.fault_place(node, l, &f, first),
            got: f.got,
            criterion: f.criterion,
        }
    }

    /// Finds the node whose field a Local is.
    ///
    /// # Arguments
    ///
    /// * `field` - The Local's number.
    ///
    /// # Returns
    ///
    /// The node's place and the field, or `None` if no node has it.
    fn field_node(&self, field: i64) -> Option<(usize, &Local)> {
        let recs = self.plan.recs();
        self.nodes.iter().enumerate().find_map(|(i, n)| {
            n.node
                .get(recs)
                .fields
                .iter()
                .map(|(_, l)| l.get(recs))
                .find(|l| l.id == field)
                .map(|l| (i, l))
        })
    }

    /// Makes the error about an algorithm input packing refused.
    ///
    /// # Arguments
    ///
    /// * `r` - What was refused.
    ///
    /// # Returns
    ///
    /// RawInput, naming the value, the input and why; `None` if no node
    /// has the field it read.
    fn raw_input_error(&self, r: &interp::RawFault) -> Option<RunError> {
        let (node, l) = self.field_node(r.field)?;
        let first = match self.whole_of(l) {
            Some(_) => None,
            None => self.slot_run(l).map(|r| r.0),
        };
        let f = interp::Fault {
            field: r.field,
            copy: None,
            at: r.at,
            slot: r.slot,
            criterion: 0,
            got: r.got,
        };
        Some(RunError::RawInput {
            place: self.fault_place(node, l, &f, first),
            got: r.got,
            input: self.plan.input_id(r.hook, r.input),
            why: r.why.kind(),
        })
    }

    /// Gives the place of the value a criterion that failed read.
    ///
    /// # Arguments
    ///
    /// * `node`  - The place of the node whose field holds it.
    /// * `l`     - The field.
    /// * `f`     - What failed.
    /// * `first` - The field's first slot, if it has slots.
    ///
    /// # Returns
    ///
    /// Its slot, if it has one, else where it is in the field.
    fn fault_place(
        &self,
        node: usize,
        l: &Local,
        f: &interp::Fault,
        first: Option<usize>,
    ) -> Place {
        let per = match &l.vt().enc {
            Encoding::Array(a) => slot_count(&a.elem),
            _ => 0,
        };
        match (first, f.slot) {
            (Some(first), Some(at)) => Place::Slot(SlotId {
                mission: self.id,
                index: first + f.copy.unwrap_or(0) * per + at,
            }),
            _ => Place::Whole {
                node: NodeId {
                    mission: self.id,
                    index: node,
                },
                field: f.field,
                copy: f.copy,
                at: f.at,
            },
        }
    }

    /// Checks, after packing, that each packet length or checksum the
    /// program set for a node agrees with what packing wrote: only when
    /// it set one, the bytes are decoded again to read them. Under
    /// `--resolve-open check-encode:reject` a checksum the program set is
    /// refused whatever its value (undefined 93).
    ///
    /// # Arguments
    ///
    /// * `node`  - The node's place.
    /// * `n`     - The node.
    /// * `store` - The current values.
    /// * `ws`    - The workspace, which decoding fills.
    /// * `bytes` - The packet packing wrote.
    ///
    /// # Errors
    ///
    /// Computed, naming the slot, for one that doesn't agree; CheckGiven,
    /// naming the slot, for a checksum set under `check-encode:reject`.
    fn check_computed(
        &self,
        node: usize,
        n: &Shared<Node>,
        store: &Store,
        ws: &mut Workspace,
        bytes: &[u8],
    ) -> Result<(), RunError> {
        let set = &self.computed_slots[node];
        let Some(&(given, _)) =
            set.iter().find(|&&(slot, _)| store.program_set[slot])
        else {
            return Ok(());
        };
        if self.resolve.is("check-encode", "reject") {
            return Err(RunError::CheckGiven {
                slot: SlotId {
                    mission: self.id,
                    index: given,
                },
            });
        }
        interp::decode(n, bytes, &self.plan, ws).map_err(RunError::Packet)?;
        for &(slot, id) in set {
            if !store.program_set[slot] {
                continue;
            }
            let wrote = ws.vals.val(id).map(to_datum);
            let slot = SlotId {
                mission: self.id,
                index: slot,
            };
            if wrote.is_none() || wrote != store.given_raw(slot.index) {
                return Err(RunError::Computed { slot });
            }
        }
        Ok(())
    }

    /// Checks, before packing, that each value a node fixes, such as an
    /// argument assignment's, that the program set, or that still holds
    /// its initialValue, has the value it fixes: one set as an
    /// engineering value is that value, and one set raw is the raw value
    /// encoding it gives. One unpacking filled is written over. One a
    /// telemetry container's RestrictionCriteria fixes that has no value
    /// is filled in under `--resolve-open restriction-encode:fill-missing`,
    /// and refused under its other readings (incomplete 7); one a
    /// RestrictionCriteria in CommandMetaData fixes is filled in under
    /// every reading, as the Element Description says (660.1-G-2,
    /// 4.4.5.2.4.8, p. 4-168).
    ///
    /// # Arguments
    ///
    /// * `node`   - The node's place.
    /// * `store`  - The current values.
    /// * `vals`   - The values of the packet, which a calibrator turning
    ///              the fixed value into a raw one reads.
    /// * `waived` - The criteria packing waives (see
    ///              [`Mission::pack_waiving`]): the values they fix aren't
    ///              checked.
    ///
    /// # Errors
    ///
    /// Requires, naming the slot, its value and the criterion, for one
    /// that doesn't; NotGiven, naming the slot and the criterion, for one
    /// a telemetry container's RestrictionCriteria fixes that is unset,
    /// unless `restriction-encode:fill-missing`.
    fn check_fixed(
        &self,
        node: usize,
        store: &Store,
        vals: &dyn Look,
        waived: &[interp::Waiver],
    ) -> Result<(), RunError> {
        let checks = self.fixed_checks[node].iter();
        for (k, (slot, want, criterion)) in checks.enumerate() {
            // A value a block's step gives in place of an assignment's.
            if waived.iter().any(|w| w.slot == *slot) {
                continue;
            }
            // An initialValue the store still holds is checked too,
            // though the program didn't give it.
            if !store.program_set[*slot] && !store.from_initial[*slot] {
                // One unpacking filled has a value, which is written
                // over; one with none is filled in only under
                // fill-missing.
                if self.fixed_by_restriction[node][k]
                    && store.values.val(*slot as i64).is_none()
                    && !self.resolve.is("restriction-encode", "fill-missing")
                {
                    return Err(RunError::NotGiven {
                        slot: SlotId {
                            mission: self.id,
                            index: *slot,
                        },
                        criterion: *criterion,
                    });
                }
                continue;
            }
            // Under assignment-initial:assignment-wins, an assignment
            // fixes the value, and an initialValue is only where the slot
            // starts.
            if store.from_initial[*slot] && self.fixed_by_assignment[node][k] {
                continue;
            }
            let i = *slot as i64;
            let (is, got) = match store.raw_set[*slot] {
                true => match store.raws.val(i) {
                    Some(r) => (
                        interp::raw_is(&self.slot_types[*slot], want, r, vals),
                        Some(r),
                    ),
                    None => (false, None),
                },
                false => {
                    let v = store.values.val(i);
                    (v.map(to_datum) == Some(to_datum(want)), v)
                }
            };
            if is {
                continue;
            }
            return Err(RunError::Requires {
                place: Place::Slot(SlotId {
                    mission: self.id,
                    index: *slot,
                }),
                got: shown(got),
                criterion: *criterion,
            });
        }
        Ok(())
    }

    /// Checks, before packing, each entry of a node with slots of its
    /// own, such as the copies of a repeated container, as
    /// [`Mission::check_copies`], [`Mission::check_requires`] and
    /// [`Mission::check_counted`] check it, and the copies of a repeated
    /// container kept whole, as `check_requires` checks them.
    ///
    /// # Arguments
    ///
    /// * `node`  - The node's place.
    /// * `n`     - The node packed.
    /// * `store` - The current values.
    /// * `ws`    - The workspace, holding the node's fields.
    ///
    /// # Errors
    ///
    /// The first of the checks' errors.
    fn check_entries(
        &self,
        node: usize,
        n: &Shared<Node>,
        store: &Store,
        ws: &Workspace,
    ) -> Result<(), RunError> {
        let recs = self.plan.recs();
        let nb = n.get(recs);
        for (_, l) in &nb.fields {
            let l = l.get(recs);
            let vt = l.vt();
            let Encoding::Array(e) = &vt.enc else {
                continue;
            };
            let slots = match self.entry_by_id.contains_key(&l.id) {
                true => self.slot_run(l),
                false => None,
            };
            match slots {
                Some((first, _)) => {
                    self.check_copies(e, first, store)?;
                    self.check_requires(node, l, Some(first), ws)?;
                    self.check_counted(nb, l, e, first, ws)?;
                }
                None if super::is_container_copies(vt) => {
                    self.check_requires(node, l, None, ws)?;
                }
                None => {}
            }
        }
        Ok(())
    }

    /// Checks, before packing, that each copy of a repeated container
    /// that has slots meets the container's own criteria, such as an
    /// argument assignment it inherits, so that the error names the
    /// member, what it needs and what it is.
    ///
    /// # Arguments
    ///
    /// * `node`  - The node's place.
    /// * `l`     - The entry's field, an array of its copies.
    /// * `first` - Its first slot, or `None` for copies kept whole.
    /// * `ws`    - The workspace, holding the node's fields.
    ///
    /// # Errors
    ///
    /// Requires, for a copy that doesn't meet a criterion.
    fn check_requires(
        &self,
        node: usize,
        l: &Local,
        first: Option<usize>,
        ws: &Workspace,
    ) -> Result<(), RunError> {
        let Some(v) = ws.vals.val(l.id) else {
            return Ok(());
        };
        match interp::copy_fault(&self.plan, l.id, l.vt(), v, &ws.vals) {
            Some(f) => Err(RunError::Requires {
                place: self.fault_place(node, l, &f, first),
                got: f.got,
                criterion: f.criterion,
            }),
            None => Ok(()),
        }
    }

    /// Checks, before packing, that an entry with slots of its own whose
    /// count is a value of the packet the program sets, such as Plan's
    /// Leg.Count, has as many copies set as that value gives. Counts the
    /// packet works out are checked after it is packed.
    ///
    /// # Arguments
    ///
    /// * `nb`    - The node packed.
    /// * `l`     - The entry's field.
    /// * `e`     - Its type's encoding, an array of its copies.
    /// * `first` - Its first slot.
    /// * `ws`    - The workspace, holding the node's fields.
    ///
    /// # Errors
    ///
    /// Copies, with Count, naming the count's slot and the entry's first,
    /// for a count the copies set don't give.
    fn check_counted(
        &self,
        nb: &Node,
        l: &Local,
        e: &crate::model::ArrayEnc,
        first: usize,
        ws: &Workspace,
    ) -> Result<(), RunError> {
        let recs = self.plan.recs();
        let Count::Dyn(d) = &e.count else {
            return Ok(());
        };
        // Copies that encoding writes one value into
        // (repeat-encode:same-value) are given that one, whatever the
        // count; encoding checks there is one.
        if e.same {
            return Ok(());
        }
        let (Some(c), Some(Val::Arr(_, used))) = (&d.local, ws.vals.val(l.id))
        else {
            return Ok(());
        };
        let c = c.get(recs);
        // A count the packet works out, and one in a lookup or of a
        // member of the same copy, isn't one the program sets here.
        if d.lookup.is_some()
            || d.member.is_some()
            || nb.derived.0.iter().any(|x| x.0.get(recs).id == c.id)
        {
            return Ok(());
        }
        // An entry that may be left out, such as one choice of an
        // IndirectParameterRefEntry, with no copies set is taken to be
        // left out here; if it is there after all, encoding says so.
        if *used == 0 && l.optional {
            return Ok(());
        }
        let Some(want) = interp::outer_count(&e.count, &ws.vals) else {
            return Ok(());
        };
        if want == *used {
            return Ok(());
        }
        let owner = self.params.iter().chain(self.args.iter());
        let slot = owner
            .filter(|o| o.key == c.key)
            .find_map(|o| self.slot(o, &d.members, "entry", "").ok());
        match slot {
            Some(slot) => Err(RunError::Copies {
                fault: CopyFault::Count,
                slot,
                other: SlotId {
                    mission: self.id,
                    index: first,
                },
            }),
            None => Ok(()),
        }
    }

    /// Checks the copies or elements of an entry with slots of its own
    /// before packing: they are set from the first, with none left out,
    /// and each is set whole.
    ///
    /// # Arguments
    ///
    /// * `e`     - The entry's type's encoding, an array of its copies.
    /// * `first` - The entry's first slot.
    /// * `store` - The current values.
    ///
    /// # Errors
    ///
    /// Copies, with Gap for a copy set after one that isn't, or Partial
    /// for a copy only some of whose slots are set, other than elements
    /// of an array whose count another value gives.
    fn check_copies(
        &self,
        e: &crate::model::ArrayEnc,
        first: usize,
        store: &Store,
    ) -> Result<(), RunError> {
        let per = slot_count(&e.elem);
        let set =
            |i: usize| store.raw_set[i] || store.values.val(i as i64).is_some();
        let slot = |index: usize| SlotId {
            mission: self.id,
            index,
        };
        let fault = |fault, s, o| RunError::Copies {
            fault,
            slot: slot(s),
            other: slot(o),
        };
        // The first slot of the first copy with nothing set.
        let mut empty = None;
        for c in 0..array_len(e) {
            let at = first + c * per;
            let Some(some) = (at..at + per).find(|&i| set(i)) else {
                empty.get_or_insert(at);
                continue;
            };
            if let Some(e) = empty {
                return Err(fault(CopyFault::Gap, some, e));
            }
            if let Some(miss) = (at..at + per)
                .find(|&i| !set(i) && slot_required(&e.elem, i - at))
            {
                return Err(fault(CopyFault::Partial, miss, some));
            }
        }
        Ok(())
    }

    /// Checks, after packing, that each value the node works out from
    /// another's size or count -- a count or ending index of an entry's
    /// copies, a string's or array's size field -- agrees with the value
    /// the program set for it, if it set one.
    ///
    /// # Arguments
    ///
    /// * `n`     - The node packed.
    /// * `store` - The current values.
    /// * `ws`    - The workspace packing filled.
    ///
    /// # Errors
    ///
    /// Copies, with Count, for a count of an entry with slots of its own
    /// that the copies set don't give; Computed, for any other value the
    /// program set that the node works out otherwise.
    fn check_worked_out(
        &self,
        n: &Shared<Node>,
        store: &Store,
        ws: &Workspace,
    ) -> Result<(), RunError> {
        let slot_id = |index| SlotId {
            mission: self.id,
            index,
        };
        for (l, (c, _)) in &n.get(self.plan.recs()).derived.0 {
            let (l, c) = (l.get(self.plan.recs()), c.get(self.plan.recs()));
            let Some((slot, 1)) = self.slot_run(l) else {
                continue;
            };
            // A value unpacking kept, or none, is worked out again.
            if !store.program_set[slot] {
                continue;
            }
            let held = if store.raw_set[slot] {
                store.raws.val(slot as i64)
            } else {
                store.values.val(slot as i64)
            };
            let agree = match (held, ws.vals.val(l.id)) {
                (Some(Val::Int(a)), Some(Val::Int(b))) => a == b,
                _ => false,
            };
            if agree {
                continue;
            }
            let copies = self
                .entry_by_id
                .contains_key(&c.id)
                .then(|| self.slot_run(c))
                .flatten();
            return Err(match copies {
                Some((first, _)) => RunError::Copies {
                    fault: CopyFault::Count,
                    slot: slot_id(slot),
                    other: slot_id(first),
                },
                None => RunError::Computed {
                    slot: slot_id(slot),
                },
            });
        }
        Ok(())
    }
}
