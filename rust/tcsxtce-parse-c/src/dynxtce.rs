//! The run-time codec, [`tcsxtce_parse::dynxtce`], for C: the
//! `xtce_dyn_` functions. It holds the Rust codec's objects behind opaque
//! pointers and its handles as plain structs, and does nothing the Rust
//! codec doesn't.
//!
//! Conventions:
//!
//! - A function that can fail returns an `xtce_dyn_result`, by value: a
//!   status, 0 for success or a negative `XTCE_DYN_STATUS_` code, and
//!   what went wrong as codes and numbers, which `xtce_dyn_describe`
//!   turns into the message the Rust codec gives.  What a call makes goes
//!   back through its out-parameters.  Nothing is kept between calls.
//! - Text the codec gives is copied into a buffer the caller gives, as
//!   `snprintf` does: the function returns the bytes the whole text
//!   takes, without its NUL, and writes as much as fits, with a NUL.
//! - Names passed to callbacks are a pointer and a length, without a NUL.
//! - A function the application supplies takes a `void *` context first;
//!   a `free` function given with it, if not NULL, is called with the
//!   context once the codec no longer needs it. The context is kept as
//!   its address, so that the mission holding it may be sent to and
//!   shared between threads, as the header says the application allows.
//! - Handles (`xtce_dyn_space`, `xtce_dyn_node`, `xtce_dyn_slot`,
//!   `xtce_dyn_type`, `xtce_dyn_slots`) are plain data, checked against
//!   the mission on every call.
//! - Threads: a mission may be used from several threads at once, once
//!   its functions are set (setting one needs the mission alone); a
//!   store, scratch, monitor, deframer or values may be passed to another
//!   thread, but is used by one thread at a time (the header says so).
//!   A result is plain data that any thread may copy and describe.

use core::ffi::{c_char, c_int, c_void};
use std::cell::RefCell;
use std::fmt;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Arc;

use safer_ffi::prelude::*;
use tcsxtce::flat::text::Text;
use tcsxtce::packet::{Derived, PacketError, SyncError};
use tcsxtce_c::error as pk;
use tcsxtce_c::int128::xtce_i128;
use tcsxtce_c::stream::xtce_pk_sync_status;
use tcsxtce_c::text::XTCE_PK_OUTPUT_FLOAT;
use tcsxtce_c::text::{
    XTCE_PK_OUTPUT_BOOL, XTCE_PK_OUTPUT_ENUM, XTCE_PK_OUTPUT_INT,
};
use tcsxtce_parse::behaviour::Allowed;
use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::interp::{CodecError, NO_DETAIL};
use tcsxtce_parse::dynxtce::{
    from_le_bytes, AlarmLevel, Algorithm, CharacterWidthError, CopyFault,
    Datum, DocumentName, Error as ReadError, FormatError, InputView, Inputs,
    Issue, LookupError, Measured, Mission, Monitor, NodeId, Options,
    OwnedDeframer, Place, RangeOf, RawValue, Reason, Resolutions, RunError,
    Scratch, SetError, Shown, SlotId, Slots, Source, SpaceSystemId, Store,
    StreamError, StreamFault, Type, ValueSpace, WideInt, WIDE_BYTES,
};

use crate::text::put;
use tcsxtce_parse::leap::LeapTable;
use tcsxtce_parse::model::VType;
use tcsxtce_parse::setting::{render, Spelling};

mod blocks;
mod commanding;
mod cvt;
mod metadata;
mod node_meta;
use blocks::describe_step_value;
pub use blocks::*;
pub use commanding::*;
pub use cvt::*;
pub use metadata::*;
pub use node_meta::*;

/// It succeeded.
pub const XTCE_DYN_STATUS_OK: c_int = 0;
/// A document couldn't be read, or isn't XTCE the codec resolves.
pub const XTCE_DYN_STATUS_READ: c_int = -1;
/// A name wasn't found.
pub const XTCE_DYN_STATUS_LOOKUP: c_int = -2;
/// A packet didn't decode or encode.
pub const XTCE_DYN_STATUS_PACKET: c_int = -3;
/// A packet uses what the codec doesn't run yet.
pub const XTCE_DYN_STATUS_UNSUPPORTED: c_int = -4;
/// A value can't be given to a slot.
pub const XTCE_DYN_STATUS_SET: c_int = -5;
/// An argument is NULL, or a handle isn't the mission's.
pub const XTCE_DYN_STATUS_ARGUMENT: c_int = -6;
/// The codec failed inside; this is a bug.
pub const XTCE_DYN_STATUS_INTERNAL: c_int = -7;
/// A current value table refused the call, or its save couldn't be
/// restored.
pub const XTCE_DYN_STATUS_TABLE: c_int = -8;

/// The kind of value an `xtce_dyn_datum` holds: one of the
/// `XTCE_DYN_KIND_` constants.
pub type xtce_dyn_kind = i32;

/// An integer that an `int64_t` holds, in `i`.
pub const XTCE_DYN_KIND_INT: xtce_dyn_kind = 0;
/// A wider integer, in `bytes`: two's complement, least significant byte
/// first, of any width its type holds.
pub const XTCE_DYN_KIND_BIG: xtce_dyn_kind = 1;
/// A float, in `f`.
pub const XTCE_DYN_KIND_FLOAT: xtce_dyn_kind = 2;
/// An enumeration's value, in `i`.
pub const XTCE_DYN_KIND_ENUM: xtce_dyn_kind = 3;
/// A boolean, in `b`.
pub const XTCE_DYN_KIND_BOOL: xtce_dyn_kind = 4;
/// A string of UTF-8, in `bytes`, without a NUL.
pub const XTCE_DYN_KIND_STR: xtce_dyn_kind = 5;
/// Binary data, in `bytes`.
pub const XTCE_DYN_KIND_BINARY: xtce_dyn_kind = 6;
/// A time in seconds, in `f`.
pub const XTCE_DYN_KIND_TIME: xtce_dyn_kind = 7;

/// Whether a slot has a raw value, as `xtce_dyn_store_get_raw` says: one
/// of the `XTCE_DYN_RAW_` constants.
pub type xtce_dyn_raw_state = i32;

/// Nothing has set the slot.
pub const XTCE_DYN_RAW_UNSET: xtce_dyn_raw_state = 0;
/// The slot has a raw value, which was given.
pub const XTCE_DYN_RAW_VALUE: xtce_dyn_raw_state = 1;
/// The slot holds an engineering value whose raw value only encoding
/// works out, a calibrated value's or a time's: it has none until a
/// packet holding it is unpacked into the store, or a raw value is set.
/// Not a fault.
pub const XTCE_DYN_RAW_NOT_YET_ENCODED: xtce_dyn_raw_state = 2;

/// What `xtce_dyn_measure` makes of a packet's first bytes: one of the
/// `XTCE_DYN_MEASURED_` constants.
pub type xtce_dyn_measured = i32;

/// Too few bytes to tell: at least the count more are needed.
pub const XTCE_DYN_MEASURED_NEED: xtce_dyn_measured = 0;
/// The packet is the count's bytes long.
pub const XTCE_DYN_MEASURED_LENGTH: xtce_dyn_measured = 1;
/// The bytes can't start a packet of the container.
pub const XTCE_DYN_MEASURED_NOT: xtce_dyn_measured = 2;

/// A SpaceSystem of a mission.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct xtce_dyn_space {
    /// The mission's number.
    pub mission: u64,
    /// Its place in the mission's list.
    pub index: usize,
}

/// A container or meta-command of a mission.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct xtce_dyn_node {
    /// The mission's number.
    pub mission: u64,
    /// Its place in the mission's list.
    pub index: usize,
}

/// One scalar value of a mission.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct xtce_dyn_slot {
    /// The mission's number.
    pub mission: u64,
    /// Its place in the mission's list.
    pub index: usize,
}

/// A type of a mission: one of the types its slots have.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct xtce_dyn_type {
    /// The mission's number.
    pub mission: u64,
    /// Its place in the mission's list.
    pub index: usize,
}

/// The slots of a whole value: an aggregate's members, an array's
/// elements, or a scalar's one.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct xtce_dyn_slots {
    /// The mission's number.
    pub mission: u64,
    /// The first slot's place.
    pub first: usize,
    /// How many.
    pub count: usize,
}

/// A value of a slot. The bytes it gives back are the store's or the
/// storage's, valid until that next changes; `bytes` is never NULL, but
/// is empty for a value that has none.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct xtce_dyn_datum<'a> {
    /// Which of the others holds the value: an `XTCE_DYN_KIND_`
    /// constant.
    pub kind: xtce_dyn_kind,
    /// An integer or enumeration's value.
    pub i: i64,
    /// A float or time.
    pub f: f64,
    /// A boolean.
    pub b: bool,
    /// A wide integer's, string's or binary value's bytes, and how many.
    pub bytes: c_slice::Ref<'a, u8>,
}

/// A mission, which its streams keep alive while they exist.
#[derive_ReprC]
#[repr(opaque)]
pub struct xtce_dyn_mission {
    /// The mission.
    m: Arc<Mission>,
}

/// The current value of every slot of a mission.
#[derive_ReprC]
#[repr(opaque)]
pub struct xtce_dyn_store {
    /// The store.
    s: Store,
    /// The number of the mission the store is for.
    mission: u64,
    /// Where packing puts its bytes, kept from one packing to the next,
    /// with room for the mission's largest packet from the start.
    out: Buffer,
    /// A wide integer's bytes, as `xtce_dyn_store_get` gives them, with
    /// room for the mission's widest from the start.
    wide: Box<[u8]>,
}

/// A packet decoded and not yet committed.
#[derive_ReprC]
#[repr(opaque)]
pub struct xtce_dyn_scratch {
    /// The scratch.
    s: Scratch,
}

/// The alarm state that change ranges and minimum violations count.
#[derive_ReprC]
#[repr(opaque)]
pub struct xtce_dyn_monitor {
    /// The monitor.
    m: Monitor,
}

/// A stream's frame synchronizer, which keeps its mission alive.
#[derive_ReprC]
#[repr(opaque)]
pub struct xtce_dyn_deframer {
    /// The stream.
    d: OwnedDeframer,
}

/// Storage for encoding and decoding lone values of one type.
#[derive_ReprC]
#[repr(opaque)]
pub struct xtce_dyn_value_space {
    /// The storage.
    s: ValueSpace,
    /// The bytes of each integer wider than an `int64_t` that decoding
    /// gives: each scalar's room, from `at`.
    wide: Box<[u8]>,
    /// Where each scalar's room in `wide` starts, and, last, its end.
    at: Box<[usize]>,
    /// Room for each integer of more than 16 bytes that encoding is
    /// given, one for each scalar that is a wide integer.
    big: Box<[WideInt]>,
}

/// What a call that can fail gives back, by value, as Rust's `Result`
/// does: success, or which error and the numbers it carries.  It is plain
/// data, of a fixed size, which nothing needs to free and any thread may
/// copy; `xtce_dyn_describe` gives its message.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct xtce_dyn_result {
    /// 0 (`XTCE_DYN_STATUS_OK`) for success, else a negative
    /// `XTCE_DYN_STATUS_` code: the kind of failure.
    pub status: i32,
    /// Which error: an `XTCE_DYN_ERROR_` code, 0 for success.
    pub error: i32,
    /// For `XTCE_DYN_ERROR_PACKET` and `XTCE_DYN_ERROR_SET_ENCODE`, what
    /// the runtime found: an `XTCE_PK_` code, or `XTCE_DYN_PACKET_UNSET`;
    /// for `XTCE_DYN_ERROR_RAW_INPUT`, an `XTCE_PK_` code saying why;
    /// for `XTCE_DYN_ERROR_COPIES`, an `XTCE_DYN_COPIES_` code; for
    /// `XTCE_DYN_ERROR_SET_RANGE`, an `XTCE_DYN_RANGE_` code; 0 for the
    /// others.
    pub packet: i32,
    /// The number the error carries, 0 if it carries none: the bytes a
    /// value needs (`SET_SHORT`), the scalars a type has (`SET_COUNT`),
    /// the document, from 0 (`READ`), the reason, as the mission numbers
    /// names (`UNSUPPORTED`), the place of a name in the codec's list
    /// (`SET_KIND`, `NOT_FOUND`, `UNUSABLE`), which `xtce_dyn_describe`
    /// names, the other slot named, as its `xtce_dyn_slot`'s `index`
    /// (`COPIES`), the criterion, as the mission numbers names
    /// (`REQUIRES`), the input's name, numbered so (`RAW_INPUT`), the
    /// type's or encoding's `sizeInBits` (`SET_RANGE`), or why the field
    /// is left out, the include condition that can't be tested, or the
    /// canonical text of the value a constant parameter must have, as the
    /// mission numbers names (`PACKET` with `XTCE_PK_EXCLUDED`,
    /// `XTCE_PK_UNDECODABLE` or `XTCE_PK_CHANGED`, whose value found the
    /// scratch holds), the custom algorithm whose function failed, as
    /// the mission numbers names (`PACKET` with `XTCE_PK_CRITERION_FAILED`,
    /// `XTCE_PK_ALARM_FAILED`, `XTCE_PK_ALARM_LEVEL` or
    /// `XTCE_PK_CHECKSUM_FAILED`), the bits of data a CRC covers (`PACKET`
    /// with `XTCE_PK_PART_WORD`), or the place of the element assigned,
    /// counted from 0 (`PACKET` with `XTCE_PK_SHORT_ARRAY`); `SIZE_MAX` for
    /// none, and for the other `PACKET` errors.
    pub n: usize,
    /// The number of the mission `at` is of, 0 for none.
    pub mission: u64,
    /// The field or container the error is about, as the mission numbers
    /// them (`PACKET`), the node, as its `xtce_dyn_node`'s `index`
    /// (`UNSUPPORTED`; `SIZE_MAX` for a value of a type), or the slot, as
    /// its `xtce_dyn_slot`'s `index`
    /// (`COPIES`, `COMPUTED`, `REQUIRES`, `RAW_INPUT`, `SET_HELD_TWICE`,
    /// and `SET_RANGE` from `xtce_dyn_store_set`); `SIZE_MAX` for none.
    pub at: usize,
    /// For `XTCE_DYN_ERROR_REQUIRES`, `XTCE_DYN_ERROR_RAW_INPUT` and
    /// `XTCE_DYN_ERROR_SET_RANGE`, what the value is: an `XTCE_DYN_GOT_`
    /// code; `XTCE_DYN_GOT_NONE` for the others.
    pub got_kind: i32,
    /// The value, for `XTCE_DYN_GOT_INT` and `XTCE_DYN_GOT_BOOL` (0 or
    /// 1); for `XTCE_DYN_ERROR_PACKET` with `XTCE_PK_PART_WORD`, the bits
    /// in each word the CRC takes its data in, with
    /// `XTCE_PK_SHORT_ARRAY`, the elements the array has, and with
    /// `XTCE_PK_ALARM_LEVEL`, the level the algorithm gave; 0 for the
    /// others.
    pub got_i: i64,
    /// The value, for `XTCE_DYN_GOT_FLOAT`; 0 for the others.
    pub got_f: f64,
    /// For `XTCE_DYN_ERROR_REQUIRES` or `XTCE_DYN_ERROR_RAW_INPUT` about
    /// a value with no slot, `at` being `SIZE_MAX`: the node, as its
    /// `xtce_dyn_node`'s `index`; `SIZE_MAX` for the others.
    pub node: usize,
    /// For such a value, the number the codec gives the field holding
    /// it; 0 for the others.
    pub field: i64,
    /// For such a value, the copy holding it, of a field holding the
    /// copies of a repeated container; `SIZE_MAX` for the others.
    pub copy: usize,
    /// For such a value, its place among the scalars of the field, or of
    /// the copy; 0 for the others.
    pub member: usize,
    /// For a mission that couldn't be read, the document its first issue
    /// is in, by its place in the order given, from 0; `SIZE_MAX` for an
    /// issue in no one document, and for the other errors.
    pub document: usize,
    /// The line of the document the first issue is on, from 1; 0 where
    /// it isn't on one.
    pub line: usize,
    /// The column, from 1, counted in characters; 0 where the issue
    /// isn't on a line, or where only its line is known.
    pub column: usize,
    /// For a mission that couldn't be read, the number of issues its
    /// `xtce_dyn_read_error` holds; 0 for the others.
    pub issues: usize,
    /// Room for what a later version adds; 0.
    pub reserved: [u64; 4],
}

/// The `got_kind` of a result that shows no value.
pub const XTCE_DYN_GOT_NONE: i32 = 0;
/// The `got_kind` of a result whose value is an integer or enumeration's,
/// in `got_i`.
pub const XTCE_DYN_GOT_INT: i32 = 1;
/// The `got_kind` of a result whose value is a float's or time's, in
/// `got_f`.
pub const XTCE_DYN_GOT_FLOAT: i32 = 2;
/// The `got_kind` of a result whose value is a boolean's, in `got_i`.
pub const XTCE_DYN_GOT_BOOL: i32 = 3;
/// The `got_kind` of a result whose value is a string or binary value,
/// which `xtce_dyn_describe_in` reads from the store or scratch.
pub const XTCE_DYN_GOT_TEXT: i32 = 4;

/// A buffer a caller gives for text, and where the length the text needs
/// goes: the text is written into `buf` as `snprintf` does, as much as
/// fits, ended by a NUL, and `len` is given the bytes the whole text
/// takes, without its NUL, so that a caller whose buffer was too small
/// knows what to make room for.  The bytes are the caller's; nothing is
/// kept.
struct Told<'a> {
    /// Where the text goes; may be empty.
    buf: c_slice::Mut<'a, u8>,
    /// Where the bytes the whole text takes go, or `None` for C's NULL.
    len: Option<&'a mut usize>,
}

impl<'a> Told<'a> {
    /// Makes a caller's buffer for text.
    ///
    /// # Arguments
    ///
    /// * `buf` - Where the text goes.
    /// * `len` - Where the bytes it takes go, or `None`.
    ///
    /// # Returns
    ///
    /// The buffer.
    fn new(buf: c_slice::Mut<'a, u8>, len: Option<&'a mut usize>) -> Self {
        Told { buf, len }
    }
}

/// Writes text where a caller asked for it.
///
/// # Arguments
///
/// * `to`  - The caller's buffer.
/// * `msg` - The text.
fn tell(to: Told<'_>, msg: &dyn fmt::Display) {
    let mut t = Text::new(to.buf.as_slice());
    // Writing to a Text can't fail.
    let _ = fmt::Write::write_fmt(&mut t, format_args!("{msg}"));
    if let Some(len) = to.len {
        *len = t.len;
    }
}

/// Writes text where a caller asked for it, as bytes.
///
/// # Arguments
///
/// * `to`   - The caller's buffer.
/// * `text` - The text.
fn tell_bytes(to: Told<'_>, text: &[u8]) {
    let n = put(to.buf, text);
    if let Some(len) = to.len {
        *len = n;
    }
}

/// Success.
pub const XTCE_DYN_ERROR_NONE: i32 = 0;
/// An argument that may not be NULL is.
pub const XTCE_DYN_ERROR_NULL: i32 = 1;
/// A handle isn't the mission's.
pub const XTCE_DYN_ERROR_FOREIGN: i32 = 2;
/// A path is NULL or not UTF-8.
pub const XTCE_DYN_ERROR_BAD_PATH: i32 = 3;
/// A name is NULL or not UTF-8.
pub const XTCE_DYN_ERROR_BAD_NAME: i32 = 4;
/// Text that must be UTF-8 isn't.
pub const XTCE_DYN_ERROR_NOT_UTF8: i32 = 5;
/// A `--resolve-open` value isn't known.
pub const XTCE_DYN_ERROR_RESOLVE: i32 = 6;
/// Document `n` can't be read, or isn't XTCE the codec resolves.
pub const XTCE_DYN_ERROR_READ: i32 = 7;
/// The mission uses what the codec doesn't support.
pub const XTCE_DYN_ERROR_MODEL_UNSUPPORTED: i32 = 8;
/// The documents define something in terms of itself.
pub const XTCE_DYN_ERROR_CYCLE: i32 = 9;
/// Nothing of the kind `n` names was found.
pub const XTCE_DYN_ERROR_NOT_FOUND: i32 = 10;
/// What was found, of the kind `n` names, can't be used so.
pub const XTCE_DYN_ERROR_UNUSABLE: i32 = 11;
/// No algorithm is at the place asked for.
pub const XTCE_DYN_ERROR_NO_ALGORITHM: i32 = 12;
/// The mission's streams must be freed before its algorithms are set.
pub const XTCE_DYN_ERROR_STREAMS_ALIVE: i32 = 13;
/// Storage made for another type.
pub const XTCE_DYN_ERROR_OTHER_TYPE: i32 = 14;
/// No scalar of the type is at the place asked for.
pub const XTCE_DYN_ERROR_NO_SCALAR: i32 = 15;
/// Room for another number of scalars than the type has.
pub const XTCE_DYN_ERROR_SCALARS: i32 = 16;
/// An integer too wide for any type.
pub const XTCE_DYN_ERROR_TOO_WIDE: i32 = 17;
/// A packet larger than the store has room for.
pub const XTCE_DYN_ERROR_NO_ROOM: i32 = 18;
/// A wide integer larger than the store has room for.
pub const XTCE_DYN_ERROR_NO_ROOM_WIDE: i32 = 19;
/// The codec panicked: a bug.
pub const XTCE_DYN_ERROR_PANIC: i32 = 20;
/// The value is of another kind than the slot's, which `n` names.
pub const XTCE_DYN_ERROR_SET_KIND: i32 = 21;
/// The value is out of range, or has characters its type doesn't allow.
pub const XTCE_DYN_ERROR_SET_OUT_OF_RANGE: i32 = 22;
/// A slot or store of another mission.
pub const XTCE_DYN_ERROR_SET_FOREIGN: i32 = 23;
/// A value of a type was given another number of scalars than its `n`.
pub const XTCE_DYN_ERROR_SET_COUNT: i32 = 24;
/// The value needs `n` bytes, more than were given.
pub const XTCE_DYN_ERROR_SET_SHORT: i32 = 25;
/// The runtime couldn't encode the value, for `packet`.
pub const XTCE_DYN_ERROR_SET_ENCODE: i32 = 26;
/// A packet didn't decode or encode, for `packet`, at field `at`.
pub const XTCE_DYN_ERROR_PACKET: i32 = 27;
/// Node `at` uses what the codec doesn't run yet, or a value would
/// allocate in a mission read without dynamic allocations; `n` numbers the
/// reason, which `xtce_dyn_describe` gives.
pub const XTCE_DYN_ERROR_UNSUPPORTED: i32 = 28;
/// A handle, scratch or store of another mission was given to packing or
/// unpacking.
pub const XTCE_DYN_ERROR_RUN_FOREIGN: i32 = 29;
/// The copies or elements of an entry with slots of its own were set so
/// that they can't be packed: `packet` is an `XTCE_DYN_COPIES_` code,
/// `at` the slot it is about and `n` the other slot it names.
pub const XTCE_DYN_ERROR_COPIES: i32 = 30;
/// The program set a value the packet works out from another's size or
/// count, slot `at`, to something else.
pub const XTCE_DYN_ERROR_COMPUTED: i32 = 31;
/// A value doesn't meet criterion `n` that its container requires: the
/// value in slot `at`, or for one with no slot, `at` being `SIZE_MAX`,
/// the one `node`, `field`, `copy` and `member` give; `got_kind` and
/// `got_i` or `got_f` give its value.
pub const XTCE_DYN_ERROR_REQUIRES: i32 = 32;
/// A flag given to `xtce_dyn_mission_read_opts` isn't one it knows.
pub const XTCE_DYN_ERROR_FLAGS: i32 = 33;
/// The documents have an issue in them: a reference that names nothing,
/// a type that doesn't fit, a contradiction or a bad value.
pub const XTCE_DYN_ERROR_MODEL_INVALID: i32 = 34;
/// An error of a kind this interface doesn't know, or a verifier's stage,
/// a window's origin, a comparison's operator, a significance's level, a
/// stage of verification or an item of a derivation that it has no code
/// for, from a newer codec library than the interface was built for.
pub const XTCE_DYN_ERROR_UNKNOWN: i32 = 35;
/// The leap-seconds.list given to `xtce_dyn_mission_read_leap` isn't
/// usable: not in the published form, or its hash doesn't match.
pub const XTCE_DYN_ERROR_LEAP: i32 = 36;
/// A `--match-implementation` value given to
/// `xtce_dyn_mission_read_match` isn't known, or names a departure the
/// `--resolve-open` value names too.
pub const XTCE_DYN_ERROR_MATCH: i32 = 37;
/// An `xtce_dyn_input` whose `depth` is more than
/// `XTCE_DYN_INPUT_DEPTH`.
pub const XTCE_DYN_ERROR_INPUT_DEPTH: i32 = 38;
/// No verifier of the meta-command is at the place asked for.
pub const XTCE_DYN_ERROR_NO_VERIFIER: i32 = 39;
/// No significance of the meta-command is at the place asked for.
pub const XTCE_DYN_ERROR_NO_SIGNIFICANCE: i32 = 40;
/// No argument restriction of the verifier or transmission constraint is
/// at the place asked for.
pub const XTCE_DYN_ERROR_NO_RESTRICTION: i32 = 41;
/// No node of the condition is at the place asked for, or the
/// significance has no context, and so no condition.
pub const XTCE_DYN_ERROR_NO_CONDITION: i32 = 42;
/// An `XTCE_DYN_TEXT_` code that isn't one of the texts of what was asked
/// about: a verifier, a significance, a condition's node, a transmission
/// constraint, an Interlock, a parameter to set, an item of its
/// derivation, an alarm suspension, a Unit, a SpaceSystem, an
/// AncillaryData, an algorithm, a container's check or an included
/// container's argument assignment.
pub const XTCE_DYN_ERROR_NO_TEXT: i32 = 43;
/// No transmission constraint of the meta-command is at the place asked
/// for.
pub const XTCE_DYN_ERROR_NO_CONSTRAINT: i32 = 44;
/// The meta-command has no Interlock, of its own or from a base.
pub const XTCE_DYN_ERROR_NO_INTERLOCK: i32 = 45;
/// No parameter to set of the meta-command is at the place asked for.
pub const XTCE_DYN_ERROR_NO_PARAMETER_TO_SET: i32 = 46;
/// No item of the parameter to set's derivation is at the place asked
/// for, or it is set to a NewValue, and so has no derivation.
pub const XTCE_DYN_ERROR_NO_POSTFIX: i32 = 47;
/// No alarm suspension of the meta-command is at the place asked for.
pub const XTCE_DYN_ERROR_NO_SUSPENSION: i32 = 48;
/// No step of the BlockMetaCommand is at the place asked for.
pub const XTCE_DYN_ERROR_NO_STEP: i32 = 49;
/// No argument value of the block's step is at the place asked for.
pub const XTCE_DYN_ERROR_NO_STEP_ARGUMENT: i32 = 50;
/// No input of the custom algorithm is at the place asked for: past its
/// last input, a condition's node that isn't an algorithm, a verifier's
/// window of times, or an `XTCE_DYN_CHECK_` code that isn't known.
pub const XTCE_DYN_ERROR_NO_ALGORITHM_INPUT: i32 = 51;
/// No issue of the `xtce_dyn_read_error` is at the place asked for.
pub const XTCE_DYN_ERROR_NO_ISSUE: i32 = 52;
/// An integer is outside the values its slot holds: `packet`, an
/// `XTCE_DYN_RANGE_` code, says what limits it, and `n` its `sizeInBits`.
/// `got_i` is the value, `got_kind` being `XTCE_DYN_GOT_INT`, or
/// `XTCE_DYN_GOT_NONE` for one an `int64_t` doesn't hold; from
/// `xtce_dyn_store_set`, `at` is the slot.
pub const XTCE_DYN_ERROR_SET_RANGE: i32 = 53;
/// A custom algorithm's input reads the engineering value of a value set
/// raw, and no engineering value of its type gives that raw value: the
/// value in slot `at`, or for one with no slot, `at` being `SIZE_MAX`,
/// the one `node`, `field`, `copy` and `member` give; `got_kind` and
/// `got_i` or `got_f` give the raw value, `n` the input's name, as the
/// mission numbers names, and `packet`, an `XTCE_PK_` code, why.
pub const XTCE_DYN_ERROR_RAW_INPUT: i32 = 54;
/// What was asked about has no duration of the kind asked for: a
/// verifier's window given by algorithms, or with no timeToStartChecking,
/// a transmission constraint with no timeOut, or an `XTCE_DYN_CHECK_`
/// code that isn't known.
pub const XTCE_DYN_ERROR_NO_DURATION: i32 = 55;
/// The type has no ToString, and so no NumberFormat to show a value with,
/// or the value given isn't an integer or a float.
pub const XTCE_DYN_ERROR_NO_FORMAT: i32 = 56;
/// The value can't be shown as text as its type's NumberFormat asks:
/// `packet`, an `XTCE_PK_` code, says why (`XTCE_PK_UNFORMATTABLE`,
/// `XTCE_PK_OUT_OF_RANGE` or `XTCE_PK_NO_SPACE`), and for
/// `XTCE_PK_UNFORMATTABLE` `n` numbers the reason, which
/// `xtce_dyn_describe` gives.
pub const XTCE_DYN_ERROR_FORMAT: i32 = 57;
/// A value a BlockMetaCommand's step gives can't be given to its
/// argument: `at` is the block, as its `xtce_dyn_block`'s `index`, `n` the
/// step and `member` the value's place among those the step gives, each
/// from 0, as `xtce_dyn_block_step_argument` numbers them.
pub const XTCE_DYN_ERROR_BLOCK_STEP_VALUE: i32 = 58;
/// A value in slot `at` that criterion `n` of a telemetry container's
/// RestrictionCriteria fixes isn't set, which `--resolve-open
/// restriction-encode:must-give` and `restriction-encode:reject` refuse
/// (incomplete 7).
pub const XTCE_DYN_ERROR_NOT_GIVEN: i32 = 59;
/// The program set the field of an error check in slot `at`, which
/// `--resolve-open check-encode:reject` refuses (undefined 93).
pub const XTCE_DYN_ERROR_CHECK_GIVEN: i32 = 60;
/// An `--allow-behaviour` value given to `xtce_dyn_mission_read_allow`
/// isn't a kind of behaviour, or has an empty item or white space other
/// than one space after a comma.
pub const XTCE_DYN_ERROR_ALLOW: i32 = 61;
/// No Unit of the slot's type is at the place asked for.
pub const XTCE_DYN_ERROR_NO_UNIT: i32 = 62;
/// The top of a mission, which is no SpaceSystem of the documents, was
/// asked what a SpaceSystem says of itself.
pub const XTCE_DYN_ERROR_TOP: i32 = 63;
/// No AncillaryData of the item is at the place asked for.
pub const XTCE_DYN_ERROR_NO_ANCILLARY: i32 = 64;
/// The item asked for a parameter's ParameterProperties isn't a
/// parameter.
pub const XTCE_DYN_ERROR_NOT_PARAMETER: i32 = 65;
/// The item asked for an algorithm's information isn't an algorithm.
pub const XTCE_DYN_ERROR_NOT_ALGORITHM: i32 = 66;
/// The slot asked for an integer type's sizeInBits isn't of an integer
/// type.
pub const XTCE_DYN_ERROR_NOT_INTEGER: i32 = 67;
/// The slot asked for a string type's characterWidth isn't of a string
/// type.
pub const XTCE_DYN_ERROR_NOT_STRING: i32 = 68;
/// A kind of item that isn't one of the `XTCE_DYN_ITEM_` codes.
pub const XTCE_DYN_ERROR_ITEM_KIND: i32 = 69;
/// No check of the container's ErrorDetectCorrect is at the place asked
/// for.
pub const XTCE_DYN_ERROR_NO_CHECK: i32 = 70;
/// No value that an ArgumentAssignment of the meta-command's included
/// containers assigns is at the place asked for.
pub const XTCE_DYN_ERROR_NO_INCLUDED_ASSIGNMENT: i32 = 71;
/// The packet committed holds more than one value of the parameter of
/// slot `at`, and under `--resolve-open instance-zero:reject` which of
/// them the store keeps is refused (contradictory 28); the store is left
/// as it was.
pub const XTCE_DYN_ERROR_SET_HELD_TWICE: i32 = 72;

/// What limits an `XTCE_DYN_ERROR_SET_RANGE` value: a calibrated integer
/// type, or one held as text, with `signed="false"`.
pub const XTCE_DYN_RANGE_UNSIGNED_TYPE: i32 = 0;
/// Such a type with `signed="true"`.
pub const XTCE_DYN_RANGE_SIGNED_TYPE: i32 = 1;
/// An uncalibrated integer's `unsigned` IntegerDataEncoding.
pub const XTCE_DYN_RANGE_UNSIGNED: i32 = 2;
/// Its `twosComplement` IntegerDataEncoding.
pub const XTCE_DYN_RANGE_TWOS_COMPLEMENT: i32 = 3;
/// Its `signMagnitude` IntegerDataEncoding.
pub const XTCE_DYN_RANGE_SIGN_MAGNITUDE: i32 = 4;
/// Its `onesComplement` IntegerDataEncoding.
pub const XTCE_DYN_RANGE_ONES_COMPLEMENT: i32 = 5;
/// Its `BCD` IntegerDataEncoding.
pub const XTCE_DYN_RANGE_BCD: i32 = 6;
/// Its `packedBCD` IntegerDataEncoding.
pub const XTCE_DYN_RANGE_PACKED_BCD: i32 = 7;

/// A flag of `xtce_dyn_mission_read_opts`: values whose size has no
/// largest value may allocate while the mission runs. Strings and binary
/// values with no largest size of their own start empty and grow; a
/// value of a type holding an array with no largest count may be decoded
/// alone. Without it, nothing allocates once the mission is read.
pub const XTCE_DYN_DYNAMIC_ALLOCATIONS: u32 = 1;

/// The history depth `xtce_dyn_mission_read_schema` and the functions
/// before it read a mission with: the most values before the latest a
/// condition may read from a current value table by a negative
/// `instance`, as Rust's `HISTORY_DEPTH` gives it.
pub const XTCE_DYN_HISTORY_DEPTH: u32 = tcsxtce_parse::dynxtce::HISTORY_DEPTH;

/// Two rooms given to `xtce_dyn_mission_read_table` name the same
/// parameter: `n` is the second's place among them, from 0.
pub const XTCE_DYN_ERROR_ROOM_TWICE: i32 = 85;
/// A stream's InvertAlgorithm gave no answer, or one that is neither 0
/// nor 1, which stopped the stream: `packet` is `XTCE_PK_INVERT_FAILED`
/// or `XTCE_PK_INVERT_ANSWER`, `at` which stream's (0 for the one pushed
/// to, 1 for the one its input comes from, and so on), `n` the bit or
/// level the algorithm was given and `got_i` its answer, 0 for none; the
/// push's `why` names the stream and the algorithm.
pub const XTCE_DYN_ERROR_INVERT: i32 = 86;
/// A CustomStream's DecodingAlgorithm returned false: it can't decode the
/// bytes it was given, which stopped the stream: `packet` is
/// `XTCE_PK_DECODE_FAILED` and `at` which stream's (0 for the one pushed
/// to, 1 for the one its input comes from, and so on); the push's `why`
/// names the stream and the algorithm.
pub const XTCE_DYN_ERROR_DECODE: i32 = 87;
/// Under `--resolve-open frames-given:reject`, the bytes pushed to a
/// stream complete a frame whose sync pattern was found outside Lock,
/// which stopped the stream: `packet` is `XTCE_PK_FRAME_OUTSIDE_LOCK`,
/// `at` which stream's frame (0 for the one pushed to, 1 for the one its
/// input comes from, and so on) and `n` the bit of that stream the frame
/// starts at; the push's `why` names the stream and the state the pattern
/// was found in.
pub const XTCE_DYN_ERROR_FRAME_OUTSIDE_LOCK: i32 = 88;
/// Under `--resolve-open frame-too-long:reject`, the bytes pushed to a
/// stream complete a variable frame stream's frame longer than the
/// largest container it holds, which stopped the stream: `packet` is
/// `XTCE_PK_FRAME_TOO_LONG`, `at` which stream's frame (0 for the one
/// pushed to, 1 for the one its input comes from, and so on) and `n` the
/// most bits that stream's frame may have; the push's `why` names the
/// stream.
pub const XTCE_DYN_ERROR_FRAME_TOO_LONG: i32 = 89;

/// The `packet` of XTCE_DYN_ERROR_COPIES: slot `at`, of a later copy, is
/// set, but slot `n`, of an earlier copy with nothing set, isn't.
pub const XTCE_DYN_COPIES_GAP: i32 = 1;
/// The `packet` of XTCE_DYN_ERROR_COPIES: slot `at` has no value, but
/// slot `n`, of the same copy, has one.
pub const XTCE_DYN_COPIES_PARTIAL: i32 = 2;
/// The `packet` of XTCE_DYN_ERROR_COPIES: slot `at`, a count or ending
/// index, is set, but not to what the copies set from slot `n` on give.
pub const XTCE_DYN_COPIES_COUNT: i32 = 3;

/// The faults of XTCE_DYN_ERROR_COPIES, by their `packet` codes.
const COPY_FAULTS: [(i32, CopyFault); 3] = [
    (XTCE_DYN_COPIES_GAP, CopyFault::Gap),
    (XTCE_DYN_COPIES_PARTIAL, CopyFault::Partial),
    (XTCE_DYN_COPIES_COUNT, CopyFault::Count),
];

/// The `packet` of a field that has no value to pack: the store holds
/// none, and it has no include condition.  The packet runtime's codes
/// have none of their own for it, as its fields always hold a value.
pub const XTCE_DYN_PACKET_UNSET: i32 = 18;

/// The message of each error that carries nothing more than its code.
const MESSAGES: [(i32, &str); 49] = [
    (XTCE_DYN_ERROR_NULL, "a NULL argument"),
    (
        XTCE_DYN_ERROR_FOREIGN,
        "a handle of another mission, or not a handle",
    ),
    (XTCE_DYN_ERROR_BAD_PATH, "a NULL or non-UTF-8 path"),
    (XTCE_DYN_ERROR_BAD_NAME, "a NULL or non-UTF-8 name"),
    (XTCE_DYN_ERROR_NOT_UTF8, "not UTF-8"),
    (
        XTCE_DYN_ERROR_RESOLVE,
        "no such resolution of what XTCE leaves open",
    ),
    (
        XTCE_DYN_ERROR_MODEL_UNSUPPORTED,
        "the mission uses what the codec doesn't support",
    ),
    (
        XTCE_DYN_ERROR_MODEL_INVALID,
        "the documents have an issue in them",
    ),
    (
        XTCE_DYN_ERROR_CYCLE,
        "the documents define something in terms of itself",
    ),
    (XTCE_DYN_ERROR_FLAGS, "a flag that isn't known"),
    (XTCE_DYN_ERROR_NO_ALGORITHM, "no such algorithm"),
    (
        XTCE_DYN_ERROR_STREAMS_ALIVE,
        "the mission's streams must be freed before its algorithms are set",
    ),
    (XTCE_DYN_ERROR_OTHER_TYPE, "storage of another type"),
    (XTCE_DYN_ERROR_NO_SCALAR, "no such scalar of the type"),
    (
        XTCE_DYN_ERROR_SCALARS,
        "room for another number of scalars than the type has",
    ),
    (XTCE_DYN_ERROR_TOO_WIDE, "an integer too wide"),
    (
        XTCE_DYN_ERROR_NO_ROOM,
        "a packet larger than the store has room for",
    ),
    (
        XTCE_DYN_ERROR_NO_ROOM_WIDE,
        "a wide integer larger than the store has room for",
    ),
    (XTCE_DYN_ERROR_PANIC, "the codec panicked"),
    (XTCE_DYN_ERROR_LEAP, "a leap-seconds.list that isn't usable"),
    (
        XTCE_DYN_ERROR_MATCH,
        "a --match-implementation value that isn't known",
    ),
    (
        XTCE_DYN_ERROR_ALLOW,
        "an --allow-behaviour value that isn't a kind of behaviour",
    ),
    (
        XTCE_DYN_ERROR_ROOM_TWICE,
        "a room for a parameter that an earlier room names too: give \
         each parameter's room once",
    ),
    (
        XTCE_DYN_ERROR_INPUT_DEPTH,
        "an input path with more steps than XTCE_DYN_INPUT_DEPTH",
    ),
    (
        XTCE_DYN_ERROR_NO_VERIFIER,
        "no verifier of the meta-command at the place asked for",
    ),
    (
        XTCE_DYN_ERROR_NO_SIGNIFICANCE,
        "no significance of the meta-command at the place asked for",
    ),
    (
        XTCE_DYN_ERROR_NO_RESTRICTION,
        "no argument restriction of the verifier or transmission \
         constraint at the place asked for",
    ),
    (
        XTCE_DYN_ERROR_NO_CONDITION,
        "no node of the condition at the place asked for, or a \
         significance with no context",
    ),
    (
        XTCE_DYN_ERROR_NO_TEXT,
        "an XTCE_DYN_TEXT_ code that isn't one of the texts of what was \
         asked about",
    ),
    (
        XTCE_DYN_ERROR_NO_CONSTRAINT,
        "no transmission constraint of the meta-command at the place \
         asked for",
    ),
    (
        XTCE_DYN_ERROR_NO_INTERLOCK,
        "the meta-command has no Interlock, of its own or from a base",
    ),
    (
        XTCE_DYN_ERROR_NO_PARAMETER_TO_SET,
        "no parameter to set of the meta-command at the place asked for",
    ),
    (
        XTCE_DYN_ERROR_NO_POSTFIX,
        "no item of the derivation at the place asked for, or a parameter \
         to set to a NewValue",
    ),
    (
        XTCE_DYN_ERROR_NO_SUSPENSION,
        "no alarm suspension of the meta-command at the place asked for",
    ),
    (
        XTCE_DYN_ERROR_NO_STEP,
        "no step of the BlockMetaCommand at the place asked for",
    ),
    (
        XTCE_DYN_ERROR_NO_STEP_ARGUMENT,
        "no argument value of the block's step at the place asked for",
    ),
    (
        XTCE_DYN_ERROR_NO_ALGORITHM_INPUT,
        "no input of the custom algorithm at the place asked for",
    ),
    (
        XTCE_DYN_ERROR_NO_ISSUE,
        "no issue of the read error at the place asked for",
    ),
    (
        XTCE_DYN_ERROR_NO_DURATION,
        "no duration of the kind asked for: a window given by algorithms \
         or with no start, or a constraint with no timeOut",
    ),
    (
        XTCE_DYN_ERROR_NO_UNIT,
        "no Unit of the slot's type at the place asked for",
    ),
    (
        XTCE_DYN_ERROR_TOP,
        "the top of the mission, which is no SpaceSystem of the documents \
         and says nothing of itself: ask of one of its SpaceSystems",
    ),
    (
        XTCE_DYN_ERROR_NO_ANCILLARY,
        "no AncillaryData of the item at the place asked for",
    ),
    (
        XTCE_DYN_ERROR_NOT_PARAMETER,
        "the item isn't a parameter, the only kind with \
         ParameterProperties",
    ),
    (
        XTCE_DYN_ERROR_NOT_ALGORITHM,
        "the item isn't an algorithm of an AlgorithmSet",
    ),
    (
        XTCE_DYN_ERROR_NOT_INTEGER,
        "the slot's type isn't an integer type, the only kind with a \
         sizeInBits of its own",
    ),
    (
        XTCE_DYN_ERROR_ITEM_KIND,
        "a kind of item that isn't one of the XTCE_DYN_ITEM_ codes",
    ),
    (
        XTCE_DYN_ERROR_NO_CHECK,
        "no check of the container's ErrorDetectCorrect at the place asked \
         for",
    ),
    (
        XTCE_DYN_ERROR_NO_INCLUDED_ASSIGNMENT,
        "no value an included container's ArgumentAssignment assigns at \
         the place asked for",
    ),
    (
        XTCE_DYN_ERROR_UNKNOWN,
        "an error or value of a kind this interface doesn't know (a newer \
         library)",
    ),
];

/// The kinds a `SetError::Kind` made here, rather than by the Rust
/// codec, says the slot holds: after [`SetError::WANTS`] in the places
/// `n` gives.
const MORE_WANTS: [&str; 2] = ["a string of UTF-8", "a datum of a known kind"];

/// The `packet` code of each kind of [`PacketError`].
const PACKET_KINDS: [(i32, &str); 42] = [
    (pk::XTCE_PK_TRUNCATED, "Truncated"),
    (pk::XTCE_PK_BAD_POSITION, "BadPosition"),
    (pk::XTCE_PK_NO_MATCH, "NoMatch"),
    (pk::XTCE_PK_MISMATCH, "Mismatch"),
    (pk::XTCE_PK_OUT_OF_RANGE, "OutOfRange"),
    (pk::XTCE_PK_INVALID_STRING, "InvalidString"),
    (pk::XTCE_PK_TOO_LONG, "TooLong"),
    (pk::XTCE_PK_CALIBRATION, "Calibration"),
    (pk::XTCE_PK_NOT_INVERTIBLE, "NotInvertible"),
    (pk::XTCE_PK_MISSING, "Missing"),
    (pk::XTCE_PK_BAD_SIZE, "BadSize"),
    (pk::XTCE_PK_BAD_LENGTH, "BadLength"),
    (pk::XTCE_PK_INVALID_VALUE, "InvalidValue"),
    (pk::XTCE_PK_BAD_CHECKSUM, "BadChecksum"),
    (pk::XTCE_PK_NO_ALGORITHM, "NoAlgorithm"),
    (pk::XTCE_PK_UNUSED, "Unused"),
    (pk::XTCE_PK_NO_SPACE, "NoSpace"),
    (pk::XTCE_PK_AMBIGUOUS, "Ambiguous"),
    (pk::XTCE_PK_BAD_OVERLAY, "BadOverlay"),
    (pk::XTCE_PK_EXCLUDED, "Excluded"),
    (pk::XTCE_PK_UNTERMINATED, "Unterminated"),
    (pk::XTCE_PK_UNDECODABLE, "Undecodable"),
    (pk::XTCE_PK_UNFORMATTABLE, "Unformattable"),
    (pk::XTCE_PK_UNDEFINED, "Undefined"),
    (pk::XTCE_PK_PERCENT_OF_ZERO, "PercentOfZero"),
    (pk::XTCE_PK_TRAILING, "Trailing"),
    (pk::XTCE_PK_PART_WORD, "PartWord"),
    (pk::XTCE_PK_ONE_WAY, "OneWay"),
    (pk::XTCE_PK_CHANGED, "Changed"),
    (pk::XTCE_PK_SHORT_ARRAY, "ShortArray"),
    (pk::XTCE_PK_NO_VALUE_YET, "NoValueYet"),
    (pk::XTCE_PK_INVERT_FAILED, "InvertFailed"),
    (pk::XTCE_PK_INVERT_ANSWER, "InvertAnswer"),
    (pk::XTCE_PK_CRITERION_FAILED, "CriterionFailed"),
    (pk::XTCE_PK_ALARM_FAILED, "AlarmFailed"),
    (pk::XTCE_PK_ALARM_LEVEL, "AlarmLevel"),
    (pk::XTCE_PK_CHECKSUM_FAILED, "ChecksumFailed"),
    (pk::XTCE_PK_DECODE_FAILED, "DecodeFailed"),
    (pk::XTCE_PK_FRAME_OUTSIDE_LOCK, "FrameOutsideLock"),
    (pk::XTCE_PK_BINARY_SPAN, "BinarySpan"),
    (pk::XTCE_PK_FRAME_TOO_LONG, "FrameTooLong"),
    (XTCE_DYN_PACKET_UNSET, "Unset"),
];

/// What the run-time codec's errors call the field they are about, whose
/// name the result holds only the number of.
const FIELD: &str = "field";

/// The result of a call that succeeded.
const OK: xtce_dyn_result = xtce_dyn_result {
    status: XTCE_DYN_STATUS_OK,
    error: XTCE_DYN_ERROR_NONE,
    packet: 0,
    n: 0,
    mission: 0,
    at: usize::MAX,
    got_kind: XTCE_DYN_GOT_NONE,
    got_i: 0,
    got_f: 0.0,
    node: usize::MAX,
    field: 0,
    copy: usize::MAX,
    member: 0,
    document: usize::MAX,
    line: 0,
    column: 0,
    issues: 0,
    reserved: [0; 4],
};

/// Makes the result of a failure.
///
/// # Arguments
///
/// * `status` - The `XTCE_DYN_STATUS_` code.
/// * `error`  - The `XTCE_DYN_ERROR_` code.
///
/// # Returns
///
/// The result, carrying nothing more.
const fn fail(status: c_int, error: i32) -> xtce_dyn_result {
    xtce_dyn_result {
        status,
        error,
        ..OK
    }
}

/// Gives the place of a name in a list, for a result's `n`.
///
/// # Arguments
///
/// * `list` - The list.
/// * `name` - The name.
///
/// # Returns
///
/// Its place, or the list's length if it isn't there.
fn place(list: &[&str], name: &str) -> usize {
    list.iter().position(|w| *w == name).unwrap_or(list.len())
}

/// Gives the `packet` code of a runtime's error.
///
/// # Arguments
///
/// * `e` - The error.
///
/// # Returns
///
/// Its code.
fn packet_code(e: &PacketError) -> i32 {
    kind_code(e.kind())
}

/// Gives the `XTCE_PK_` code of a kind of the codec's error.
///
/// # Arguments
///
/// * `k` - The kind, as `PacketError::kind` names it.
///
/// # Returns
///
/// The code, or 0 for a kind this interface doesn't know.
fn kind_code(k: &str) -> i32 {
    PACKET_KINDS
        .iter()
        .find(|(_, n)| *n == k)
        .map_or(0, |(c, _)| *c)
}

/// Gives a runtime's error from its `packet` code, as the run-time codec
/// makes it.
///
/// # Arguments
///
/// * `code` - The code.
///
/// # Returns
///
/// The error, or `None` for a code that is no error's.
fn packet_error(code: i32) -> Option<PacketError> {
    let (_, k) = PACKET_KINDS.iter().find(|(c, _)| *c == code)?;
    PacketError::from_kind(k, FIELD, FIELD)
}

/// Gives the number a mission's handles carry.
///
/// # Arguments
///
/// * `m` - The mission.
///
/// # Returns
///
/// Its number.
fn number(m: &Mission) -> u64 {
    Mission::space_system_raw(m.top()).0
}

/// Gives the result of a value that can't be given to a slot.
///
/// # Arguments
///
/// * `status` - The `XTCE_DYN_STATUS_` code.
/// * `e`      - Why.
///
/// # Returns
///
/// The result.
fn set_error(status: c_int, e: &SetError) -> xtce_dyn_result {
    if let SetError::Range { given, bits, of } = e {
        let got = tcsxtce_parse::dynxtce::to_i128(given)
            .and_then(|x| i64::try_from(x).ok());
        let (got_kind, got_i) = match got {
            Some(x) => (XTCE_DYN_GOT_INT, x),
            None => (XTCE_DYN_GOT_NONE, 0),
        };
        return xtce_dyn_result {
            n: *bits as usize,
            packet: RangeOf::ALL
                .iter()
                .position(|k| k == of)
                .map_or(-1, |i| i as i32),
            got_kind,
            got_i,
            ..fail(status, XTCE_DYN_ERROR_SET_RANGE)
        };
    }
    let (error, n, packet) = match e {
        SetError::Kind { want } => {
            let i = place(&SetError::WANTS, want);
            let n = if i < SetError::WANTS.len() {
                i
            } else {
                i + place(&MORE_WANTS, want)
            };
            (XTCE_DYN_ERROR_SET_KIND, n, 0)
        }
        SetError::OutOfRange => (XTCE_DYN_ERROR_SET_OUT_OF_RANGE, 0, 0),
        SetError::Foreign => (XTCE_DYN_ERROR_SET_FOREIGN, 0, 0),
        SetError::Count { want } => (XTCE_DYN_ERROR_SET_COUNT, *want, 0),
        SetError::Short { need } => (XTCE_DYN_ERROR_SET_SHORT, *need, 0),
        SetError::Encode(p) => (XTCE_DYN_ERROR_SET_ENCODE, 0, packet_code(p)),
        SetError::HeldTwice { slot } => {
            let (mission, at) = Mission::slot_raw(*slot);
            return xtce_dyn_result {
                mission,
                at,
                ..fail(status, XTCE_DYN_ERROR_SET_HELD_TWICE)
            };
        }
        // A kind of error newer than this interface.
        _ => return fail(XTCE_DYN_STATUS_INTERNAL, XTCE_DYN_ERROR_UNKNOWN),
    };
    xtce_dyn_result {
        n,
        packet,
        ..fail(status, error)
    }
}

/// Gives a `SetError` from the result that carries it.
///
/// # Arguments
///
/// * `r` - The result.
///
/// # Returns
///
/// The error, or `None` if the result carries no `SetError`.
fn set_error_of(r: &xtce_dyn_result) -> Option<SetError> {
    Some(match r.error {
        XTCE_DYN_ERROR_SET_KIND => {
            let more = r.n.checked_sub(SetError::WANTS.len());
            let want = match more {
                None => SetError::WANTS[r.n],
                Some(i) => MORE_WANTS.get(i)?,
            };
            SetError::Kind { want }
        }
        XTCE_DYN_ERROR_SET_OUT_OF_RANGE => SetError::OutOfRange,
        XTCE_DYN_ERROR_SET_FOREIGN => SetError::Foreign,
        XTCE_DYN_ERROR_SET_COUNT => SetError::Count { want: r.n },
        XTCE_DYN_ERROR_SET_SHORT => SetError::Short { need: r.n },
        XTCE_DYN_ERROR_SET_ENCODE => SetError::Encode(packet_error(r.packet)?),
        XTCE_DYN_ERROR_SET_RANGE if r.got_kind == XTCE_DYN_GOT_INT => {
            SetError::Range {
                given: tcsxtce_parse::dynxtce::from_i128(i128::from(r.got_i)),
                bits: u32::try_from(r.n).ok()?,
                of: *RangeOf::ALL.get(usize::try_from(r.packet).ok()?)?,
            }
        }
        _ => return None,
    })
}

/// Gives the result of a packing or unpacking that failed.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `e`    - Why.
/// * `node` - The node packed or unpacked, if there is one.
///
/// # Returns
///
/// The result.
fn run_error(
    m: &Mission,
    e: &RunError,
    node: Option<NodeId>,
) -> xtce_dyn_result {
    match e {
        // Its two numbers in n and got_i.
        RunError::Packet(CodecError {
            error:
                error @ (PacketError::PartWord { .. }
                | PacketError::ShortArray { .. }),
            field,
            ..
        }) => xtce_dyn_result {
            packet: packet_code(error),
            n: error.numbers().0,
            got_i: i64::try_from(error.numbers().1).unwrap_or(i64::MAX),
            mission: number(m),
            at: *field as usize,
            ..fail(XTCE_DYN_STATUS_PACKET, XTCE_DYN_ERROR_PACKET)
        },
        RunError::Packet(c) => xtce_dyn_result {
            packet: packet_code(&c.error),
            n: if c.detail == NO_DETAIL {
                usize::MAX
            } else {
                c.detail as usize
            },
            // The level an AlarmLevel's algorithm gave, beside its name.
            got_i: match c.error {
                PacketError::AlarmLevel { level, .. } => level.into(),
                _ => 0,
            },
            mission: number(m),
            at: c.field as usize,
            ..fail(XTCE_DYN_STATUS_PACKET, XTCE_DYN_ERROR_PACKET)
        },
        RunError::Unsupported(w) => xtce_dyn_result {
            n: *w as usize,
            mission: number(m),
            at: node.map_or(usize::MAX, |n| Mission::node_raw(n).1),
            ..fail(XTCE_DYN_STATUS_UNSUPPORTED, XTCE_DYN_ERROR_UNSUPPORTED)
        },
        RunError::Foreign => {
            fail(XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_ERROR_RUN_FOREIGN)
        }
        RunError::Copies { fault, slot, other } => xtce_dyn_result {
            packet: COPY_FAULTS
                .iter()
                .find(|(_, f)| f == fault)
                .map_or(0, |(c, _)| *c),
            n: Mission::slot_raw(*other).1,
            mission: number(m),
            at: Mission::slot_raw(*slot).1,
            ..fail(XTCE_DYN_STATUS_PACKET, XTCE_DYN_ERROR_COPIES)
        },
        RunError::Computed { slot } => xtce_dyn_result {
            mission: number(m),
            at: Mission::slot_raw(*slot).1,
            ..fail(XTCE_DYN_STATUS_PACKET, XTCE_DYN_ERROR_COMPUTED)
        },
        RunError::CheckGiven { slot } => xtce_dyn_result {
            mission: number(m),
            at: Mission::slot_raw(*slot).1,
            ..fail(XTCE_DYN_STATUS_PACKET, XTCE_DYN_ERROR_CHECK_GIVEN)
        },
        RunError::NotGiven { slot, criterion } => xtce_dyn_result {
            mission: number(m),
            at: Mission::slot_raw(*slot).1,
            n: *criterion as usize,
            ..fail(XTCE_DYN_STATUS_PACKET, XTCE_DYN_ERROR_NOT_GIVEN)
        },
        RunError::Requires {
            place,
            got,
            criterion,
        } => placed(
            m,
            place,
            got,
            xtce_dyn_result {
                n: *criterion as usize,
                ..fail(XTCE_DYN_STATUS_PACKET, XTCE_DYN_ERROR_REQUIRES)
            },
        ),
        RunError::RawInput {
            place,
            got,
            input,
            why,
        } => placed(
            m,
            place,
            got,
            xtce_dyn_result {
                n: *input as usize,
                packet: kind_code(why),
                ..fail(XTCE_DYN_STATUS_PACKET, XTCE_DYN_ERROR_RAW_INPUT)
            },
        ),
        // A kind of error newer than this interface.
        _ => fail(XTCE_DYN_STATUS_INTERNAL, XTCE_DYN_ERROR_UNKNOWN),
    }
}

/// Fills in the place and value of a result about a value: Requires or
/// RawInput.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `place` - Where the value is.
/// * `got`   - The value.
/// * `r`     - The result, with its status, error and what else it
///             carries.
///
/// # Returns
///
/// The result, with the value and its place.
fn placed(
    m: &Mission,
    place: &Place,
    got: &Shown,
    r: xtce_dyn_result,
) -> xtce_dyn_result {
    let (got_kind, got_i, got_f) = match *got {
        Shown::Int(x) => match i64::try_from(x) {
            Ok(x) => (XTCE_DYN_GOT_INT, x, 0.0),
            Err(_) => (XTCE_DYN_GOT_NONE, 0, 0.0),
        },
        Shown::Float(x) => (XTCE_DYN_GOT_FLOAT, 0, x),
        Shown::Bool(b) => (XTCE_DYN_GOT_BOOL, i64::from(b), 0.0),
        Shown::Text => (XTCE_DYN_GOT_TEXT, 0, 0.0),
        Shown::Absent | _ => (XTCE_DYN_GOT_NONE, 0, 0.0),
    };
    let r = xtce_dyn_result {
        mission: number(m),
        got_kind,
        got_i,
        got_f,
        ..r
    };
    match *place {
        Place::Slot(slot) => xtce_dyn_result {
            at: Mission::slot_raw(slot).1,
            ..r
        },
        Place::Whole {
            node,
            field,
            copy,
            at,
        } => xtce_dyn_result {
            node: Mission::node_raw(node).1,
            field,
            copy: copy.unwrap_or(usize::MAX),
            member: at,
            ..r
        },
        // A place newer than this interface: none is named.
        _ => r,
    }
}

/// Gives the result of a lookup that found nothing it could use.
///
/// # Arguments
///
/// * `status` - The `XTCE_DYN_STATUS_` code.
/// * `e`      - Why.
///
/// # Returns
///
/// The result; the path and the paths tried aren't in it, but in the
/// message the lookup's `why` is given.
fn lookup_error(status: c_int, e: &LookupError) -> xtce_dyn_result {
    let error = if e.reason.is_some() {
        XTCE_DYN_ERROR_UNUSABLE
    } else {
        XTCE_DYN_ERROR_NOT_FOUND
    };
    xtce_dyn_result {
        n: place(&LookupError::WHATS, e.what),
        ..fail(status, error)
    }
}

/// Gives C the result of a mission that couldn't be read, with its first
/// issue's place, and, if C asked for it, every issue: once, while
/// setting up, so it may allocate.
///
/// # Arguments
///
/// * `e`   - Why.
/// * `err` - Where the read error goes, or `None`.
///
/// # Returns
///
/// The result.
fn read_error(
    e: &ReadError,
    err: Option<Out<'_, Option<repr_c::Box<xtce_dyn_read_error>>>>,
) -> xtce_dyn_result {
    let (error, n) = match e {
        ReadError::Read(r) => {
            let doc = r.issues().first().and_then(|i| i.location.as_ref());
            (XTCE_DYN_ERROR_READ, doc.map_or(0, |l| l.document))
        }
        ReadError::Unsupported(_) => (XTCE_DYN_ERROR_MODEL_UNSUPPORTED, 0),
        ReadError::Invalid(_) => (XTCE_DYN_ERROR_MODEL_INVALID, 0),
        ReadError::Cycle(_) => (XTCE_DYN_ERROR_CYCLE, 0),
        // A kind of error added later: its message says what it is.
        _ => (XTCE_DYN_ERROR_MODEL_UNSUPPORTED, 0),
    };
    let r = e.reason();
    let first = issue_of(r.issues().first());
    explain(err, r.clone());
    xtce_dyn_result {
        n,
        document: first.document,
        line: first.line,
        column: first.column,
        issues: r.issues().len(),
        ..fail(XTCE_DYN_STATUS_READ, error)
    }
}

/// Gives C where an issue is.
///
/// # Arguments
///
/// * `i` - The issue, or `None`.
///
/// # Returns
///
/// Its document, line and column, `SIZE_MAX`, 0 and 0 for what isn't
/// known.
fn issue_of(i: Option<&Issue>) -> xtce_dyn_issue {
    let at = i.and_then(|i| i.location.as_ref());
    let pos = at.and_then(|l| l.position);
    xtce_dyn_issue {
        document: at.map_or(usize::MAX, |l| l.document),
        line: pos.map_or(0, |p| p.line),
        column: pos.map_or(0, |p| p.column),
        reserved: [0; 4],
    }
}

/// Gives C what reading a mission said, where the caller asked for it:
/// once, while setting up, so it may allocate.
///
/// # Arguments
///
/// * `err` - Where it goes, or `None`.
/// * `r`   - What says it.
fn explain(
    err: Option<Out<'_, Option<repr_c::Box<xtce_dyn_read_error>>>>,
    r: Reason,
) {
    if let Some(out) = err {
        out.write(Some(Box::new(xtce_dyn_read_error { r }).into()));
    }
}

/// Makes the read error of an argument that isn't usable, which is in no
/// document.
///
/// # Arguments
///
/// * `e` - What says why.
///
/// # Returns
///
/// What it says, as one issue.
fn argument(e: &dyn fmt::Display) -> Reason {
    Reason::one(Issue::new(e.to_string()))
}

/// Gives the place and value a Requires or RawInput result is about.
///
/// # Arguments
///
/// * `r` - The result.
/// * `m` - The mission, if it is the result's.
///
/// # Returns
///
/// The mission, the place and the value; `None` without the mission, or
/// for a node it doesn't have.
fn result_place<'m>(
    r: &xtce_dyn_result,
    m: Option<&'m Mission>,
) -> Option<(&'m Mission, Place, Shown)> {
    let m = m?;
    let got = match r.got_kind {
        XTCE_DYN_GOT_INT => Shown::Int(i128::from(r.got_i)),
        XTCE_DYN_GOT_FLOAT => Shown::Float(r.got_f),
        XTCE_DYN_GOT_BOOL => Shown::Bool(r.got_i != 0),
        XTCE_DYN_GOT_TEXT => Shown::Text,
        _ => Shown::Absent,
    };
    let place = match m.slot_from_raw(r.mission, r.at) {
        Some(slot) => Place::Slot(slot),
        None => Place::Whole {
            node: m.node_from_raw(r.mission, r.node)?,
            field: r.field,
            copy: (r.copy != usize::MAX).then_some(r.copy),
            at: r.member,
        },
    };
    Some((m, place, got))
}

/// Writes a result's message.
///
/// # Arguments
///
/// * `r`    - The result.
/// * `m`    - The mission that gave it, if known, to name its field or
///            node.
/// * `from` - The store or scratch holding a string or binary value it
///            is about, if known.
/// * `f`    - Where the message goes.
///
/// # Returns
///
/// Ok.
///
/// # Errors
///
/// What writing to `f` gives.
fn describe(
    r: &xtce_dyn_result,
    m: Option<&Mission>,
    from: Option<Source<'_>>,
    f: &mut dyn fmt::Write,
) -> fmt::Result {
    let m = m.filter(|m| r.mission != 0 && number(m) == r.mission);
    let what = || LookupError::WHATS.get(r.n).copied().unwrap_or("name");
    if r.error == XTCE_DYN_ERROR_SET_RANGE
        || r.error == XTCE_DYN_ERROR_SET_HELD_TWICE
    {
        if let Some((m, slot)) =
            m.and_then(|m| Some((m, m.slot_from_raw(r.mission, r.at)?)))
        {
            write!(f, "{}: ", m.path_of_slot(slot))?;
        }
    }
    if let Some(e) = set_error_of(r) {
        return write!(f, "{e}");
    }
    if r.error == XTCE_DYN_ERROR_SET_HELD_TWICE {
        return f.write_str(SetError::HELD_TWICE);
    }
    match r.error {
        XTCE_DYN_ERROR_NONE if r.status == XTCE_DYN_STATUS_OK => {
            f.write_str("no error")
        }
        XTCE_DYN_ERROR_READ => write!(
            f,
            "document {} can't be read, or isn't XTCE the codec resolves",
            r.n + 1
        ),
        XTCE_DYN_ERROR_NOT_FOUND => write!(f, "no such {}", what()),
        XTCE_DYN_ERROR_UNUSABLE => {
            write!(f, "the {} found can't be used so", what())
        }
        XTCE_DYN_ERROR_PACKET => {
            let Some(mut error) = packet_error(r.packet) else {
                return write!(f, "unknown packet error {}", r.packet);
            };
            let field = u32::try_from(r.at).unwrap_or(u32::MAX);
            let mut detail = u32::try_from(r.n).unwrap_or(NO_DETAIL);
            // A PartWord's lengths, and a ShortArray's place and length,
            // are in n and got_i, not a name.
            match &mut error {
                PacketError::PartWord { bits, word, .. } => {
                    *bits = r.n;
                    *word = usize::try_from(r.got_i).unwrap_or(0);
                    detail = NO_DETAIL;
                }
                PacketError::ShortArray { index, size, .. } => {
                    *index = r.n;
                    *size = usize::try_from(r.got_i).unwrap_or(0);
                    detail = NO_DETAIL;
                }
                // The level beside the algorithm's name.
                PacketError::AlarmLevel { level, .. } => {
                    *level = u8::try_from(r.got_i).unwrap_or(u8::MAX);
                }
                _ => {}
            }
            let e = RunError::Packet(CodecError {
                error,
                field,
                detail,
            });
            match m {
                Some(m) => m.write_error_in_as(&e, None, Spelling::C, f),
                None => write!(f, "{e}"),
            }
        }
        XTCE_DYN_ERROR_UNSUPPORTED => {
            let w = RunError::Unsupported(u32::try_from(r.n).unwrap_or(0));
            match m {
                Some(m) => m.write_error_in_as(&w, None, Spelling::C, f),
                None => write!(f, "{w}"),
            }
        }
        XTCE_DYN_ERROR_RUN_FOREIGN => write!(f, "{}", RunError::Foreign),
        XTCE_DYN_ERROR_COPIES => {
            let fault = COPY_FAULTS.iter().find(|(c, _)| *c == r.packet);
            let slots = m.and_then(|m| {
                Some((
                    m,
                    m.slot_from_raw(r.mission, r.at)?,
                    m.slot_from_raw(r.mission, r.n)?,
                ))
            });
            match (fault, slots) {
                (Some((_, fault)), Some((m, slot, other))) => {
                    let e = RunError::Copies {
                        fault: *fault,
                        slot,
                        other,
                    };
                    m.write_error_in_as(&e, None, Spelling::C, f)
                }
                _ => write!(
                    f,
                    "the copies of an entry can't be packed as set (fault \
                     {}, slot numbers {} and {} of the mission; give the \
                     mission for their names)",
                    r.packet, r.at, r.n
                ),
            }
        }
        XTCE_DYN_ERROR_REQUIRES => {
            let criterion = u32::try_from(r.n).unwrap_or(0);
            match result_place(r, m) {
                Some((m, place, got)) => m.write_error_in_as(
                    &RunError::Requires {
                        place,
                        got,
                        criterion,
                    },
                    from,
                    Spelling::C,
                    f,
                ),
                None => write!(
                    f,
                    "a value doesn't meet a criterion its container \
                     requires (slot number {} and criterion number \
                     {criterion} of the mission; give the mission for \
                     their names)",
                    r.at
                ),
            }
        }
        XTCE_DYN_ERROR_BLOCK_STEP_VALUE => describe_step_value(r, m, f),
        XTCE_DYN_ERROR_NOT_STRING => tcsxtce_parse::setting::write(
            CharacterWidthError::NotString.marked(),
            Spelling::C,
            f,
        ),
        XTCE_DYN_ERROR_RAW_INPUT => {
            let input = u32::try_from(r.n).unwrap_or(0);
            let why = packet_error(r.packet).map(|e| e.kind());
            match (result_place(r, m), why) {
                (Some((m, place, got)), Some(why)) => m.write_error_in_as(
                    &RunError::RawInput {
                        place,
                        got,
                        input,
                        why,
                    },
                    from,
                    Spelling::C,
                    f,
                ),
                _ => write!(
                    f,
                    "a value set raw gives no engineering value, which an \
                     algorithm's input reads (slot number {} and input \
                     name number {input} of the mission; give the mission \
                     for their names)",
                    r.at
                ),
            }
        }
        XTCE_DYN_ERROR_COMPUTED => {
            match m.and_then(|m| Some((m, m.slot_from_raw(r.mission, r.at)?))) {
                Some((m, slot)) => m.write_error_in_as(
                    &RunError::Computed { slot },
                    None,
                    Spelling::C,
                    f,
                ),
                None => write!(
                    f,
                    "a value is set, but not to what the packet works out \
                     (slot number {} of the mission; give the mission for \
                     its name)",
                    r.at
                ),
            }
        }
        XTCE_DYN_ERROR_CHECK_GIVEN => {
            match m.and_then(|m| Some((m, m.slot_from_raw(r.mission, r.at)?))) {
                Some((m, slot)) => m.write_error_in_as(
                    &RunError::CheckGiven { slot },
                    None,
                    Spelling::C,
                    f,
                ),
                None => write!(
                    f,
                    "the field of an error check is set, which the \
                     mission's reading of check-encode, given in the \
                     resolve argument, refuses (slot number {} of the \
                     mission; give the mission for its name)",
                    r.at
                ),
            }
        }
        XTCE_DYN_ERROR_NOT_GIVEN => {
            let criterion = u32::try_from(r.n).unwrap_or(0);
            match m.and_then(|m| Some((m, m.slot_from_raw(r.mission, r.at)?))) {
                Some((m, slot)) => m.write_error_in_as(
                    &RunError::NotGiven { slot, criterion },
                    None,
                    Spelling::C,
                    f,
                ),
                None => write!(
                    f,
                    "a value a criterion of its container fixes isn't set \
                     (slot number {} and criterion number {criterion} of \
                     the mission; give the mission for their names)",
                    r.at
                ),
            }
        }
        // One too wide for the result to hold.
        XTCE_DYN_ERROR_SET_RANGE => write!(
            f,
            "the integer given is outside the values its {}-bit type or \
             encoding holds",
            r.n
        ),
        // The result holds which stream, but not its name, which the
        // push's why gives.
        XTCE_DYN_ERROR_INVERT => {
            write!(
                f,
                "the InvertAlgorithm of the stream {} back from the one \
                 pushed to (0 for that one), given {}, ",
                r.at, r.n
            )?;
            if r.packet == pk::XTCE_PK_INVERT_FAILED {
                f.write_str(
                    "reported that it can't say what that bit or level is \
                     once AutoInvert has inverted the stream",
                )?;
            } else {
                write!(
                    f,
                    "answered {}, which is no bit or level: it must answer \
                     0 or 1",
                    r.got_i
                )?;
            }
            f.write_str("; the push's why names the stream and the algorithm")
        }
        XTCE_DYN_ERROR_DECODE => write!(
            f,
            "the DecodingAlgorithm of the stream {} back from the one pushed \
             to (0 for that one) reported that it can't decode the bytes it \
             was given; the push's why names the stream and the algorithm",
            r.at
        ),
        // As for XTCE_DYN_ERROR_INVERT, the push's why names the stream.
        XTCE_DYN_ERROR_FRAME_OUTSIDE_LOCK => write!(
            f,
            "the stream {} back from the one pushed to (0 for that one) \
             found the sync pattern of the frame starting at its bit {} \
             outside Lock, which --resolve-open frames-given:reject \
             refuses once the frame is complete; the push's why names the \
             stream and the state",
            r.at, r.n
        ),
        // As for XTCE_DYN_ERROR_INVERT, the push's why names the stream.
        XTCE_DYN_ERROR_FRAME_TOO_LONG => write!(
            f,
            "the stream {} back from the one pushed to (0 for that one) \
             found a frame between flags of more than {} bits, the size of \
             the largest container it holds, which --resolve-open \
             frame-too-long:reject refuses; the push's why names the stream",
            r.at, r.n
        ),
        XTCE_DYN_ERROR_NO_FORMAT => write!(f, "{}", FormatError::NoFormat),
        XTCE_DYN_ERROR_FORMAT => {
            let reason =
                tcsxtce::numfmt::REASONS.get(r.n).map_or("", |(t, _)| *t);
            let field = FormatError::FIELD;
            let e = match r.packet {
                pk::XTCE_PK_OUT_OF_RANGE => PacketError::OutOfRange { field },
                pk::XTCE_PK_NO_SPACE => PacketError::NoSpace { field },
                _ => PacketError::Unformattable { field, reason },
            };
            write!(f, "{}", FormatError::Packet(e))
        }
        e if cvt::is_cvt_error(e) => cvt::describe_cvt(r, m, f),
        e => match MESSAGES.iter().find(|(c, _)| *c == e) {
            Some((_, t)) => f.write_str(t),
            None => write!(f, "unknown error {e}"),
        },
    }
}

/// Writes the message of a call's result into a buffer, as `snprintf`
/// does, from the codes the result holds: as the Rust codec says it,
/// naming the field or node it is about if the mission is given.  A
/// lookup's or a document's message lacks the path and the reader's
/// words, which the result doesn't hold, and which the lookup's and the
/// read's `why` give.  It allocates nothing, but for the message of a
/// block's step's value, given the mission, which reads the value again
/// to say why it can't be given.
///
/// # Arguments
///
/// * `r`   - The result.
/// * `m`   - The mission the call was given, or NULL.
/// * `buf` - Where the message goes.
///
/// # Returns
///
/// The bytes the message takes, without its NUL.
#[ffi_export]
pub fn xtce_dyn_describe(
    r: &xtce_dyn_result,
    m: Option<&xtce_dyn_mission>,
    buf: c_slice::Mut<'_, u8>,
) -> usize {
    let mut t = Text::new(buf.as_slice());
    // Writing to a Text can't fail.
    let _ = describe(r, m.map(|m| &*m.m), None, &mut t);
    t.len
}

/// Writes the message of a call's result into a buffer, as
/// `xtce_dyn_describe` does, with a string or binary value it is about
/// read from the store the packing read or the scratch the unpacking
/// filled.  Naming a value with no slot allocates; nothing else does.
///
/// # Arguments
///
/// * `r`       - The result.
/// * `m`       - The mission the call was given, or NULL.
/// * `store`   - The store packing read, or NULL.
/// * `scratch` - The scratch unpacking filled, or NULL; the store is
///               used if both are given.
/// * `buf`     - Where the message goes.
///
/// # Returns
///
/// The bytes the message takes, without its NUL.
#[ffi_export]
pub fn xtce_dyn_describe_in(
    r: &xtce_dyn_result,
    m: Option<&xtce_dyn_mission>,
    store: Option<&xtce_dyn_store>,
    scratch: Option<&xtce_dyn_scratch>,
    buf: c_slice::Mut<'_, u8>,
) -> usize {
    let from = match (store, scratch) {
        (Some(s), _) => Some(Source::Store(&s.s)),
        (None, Some(s)) => Some(Source::Scratch(&s.s)),
        (None, None) => None,
    };
    let mut t = Text::new(buf.as_slice());
    // Writing to a Text can't fail.
    let _ = describe(r, m.map(|m| &*m.m), from, &mut t);
    t.len
}

/// Runs the body of a call, turning a panic into an internal error.
///
/// # Arguments
///
/// * `f` - The body.
///
/// # Returns
///
/// What it returns, or `XTCE_DYN_STATUS_INTERNAL` if it panics.
fn guard(f: impl FnOnce() -> xtce_dyn_result) -> xtce_dyn_result {
    catch_unwind(AssertUnwindSafe(f)).unwrap_or_else(|_| {
        fail(XTCE_DYN_STATUS_INTERNAL, XTCE_DYN_ERROR_PANIC)
    })
}

/// Gives a C string as Rust's.
///
/// # Arguments
///
/// * `p` - The string, or NULL.
///
/// # Returns
///
/// It, or `None` if it is NULL or not UTF-8.
fn text(p: Option<char_p::Ref<'_>>) -> Option<&str> {
    p.and_then(|p| std::str::from_utf8(p.to_bytes()).ok())
}

// --- missions ----------------------------------------------------------

/// A document to read, with the name messages give it.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct xtce_dyn_document<'a> {
    /// Its name, such as its file's path, as UTF-8, or NULL to name it
    /// `document N`, N its place in the order given, from 1.
    pub name: Option<char_p::Ref<'a>>,
    /// Its text.
    pub text: c_slice::Ref<'a, u8>,
}

/// Why a mission couldn't be read: each issue and where it is, of which
/// a result holds only the first's place, and the whole message.  It is
/// made only when reading fails, and freed with
/// `xtce_dyn_read_error_free`; any number of threads may read it at once.
#[derive_ReprC]
#[repr(opaque)]
pub struct xtce_dyn_read_error {
    /// What reading said.
    r: Reason,
}

/// Where an issue of an `xtce_dyn_read_error` is, as
/// `xtce_dyn_read_error_issue` gives it.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct xtce_dyn_issue {
    /// The document it is in, by its place in the order given, from 0;
    /// `SIZE_MAX` for an issue in no one document.
    pub document: usize,
    /// The line it is on, from 1; 0 where it isn't on one.
    pub line: usize,
    /// The column, from 1, counted in characters; 0 where it isn't on a
    /// line, or where only its line is known.
    pub column: usize,
    /// Room for what a later version adds; 0.
    pub reserved: [u64; 4],
}

/// Reads and resolves a mission from documents in memory.
///
/// # Arguments
///
/// * `docs` - The documents, with their names, in the order they build
///            on one another.
/// * `opts` - How to read it.
/// * `out`  - Where the mission goes; NULL on failure.
/// * `err`  - Where why it couldn't be read goes on failure, or `None`.
///
/// # Returns
///
/// Success, `XTCE_DYN_STATUS_ARGUMENT` for a name that isn't UTF-8, or
/// `XTCE_DYN_STATUS_READ`.
fn read(
    docs: c_slice::Ref<'_, xtce_dyn_document<'_>>,
    opts: &Options,
    out: Out<'_, Option<repr_c::Box<xtce_dyn_mission>>>,
    err: Option<Out<'_, Option<repr_c::Box<xtce_dyn_read_error>>>>,
) -> xtce_dyn_result {
    let mut named = Vec::with_capacity(docs.len());
    for (i, d) in docs.as_slice().iter().enumerate() {
        let name = match d.name {
            None => DocumentName::numbered(i),
            Some(n) => match std::str::from_utf8(n.to_bytes()) {
                Ok(n) => DocumentName::new(n),
                Err(_) => {
                    out.write(None);
                    explain(
                        err,
                        argument(&format!(
                            "the name of document {} isn't UTF-8",
                            i + 1
                        )),
                    );
                    return fail(
                        XTCE_DYN_STATUS_ARGUMENT,
                        XTCE_DYN_ERROR_NOT_UTF8,
                    );
                }
            },
        };
        named.push((name, d.text.as_slice()));
    }
    match Mission::read_from_opts(named, opts) {
        Ok(m) => {
            out.write(Some(
                Box::new(xtce_dyn_mission { m: Arc::new(m) }).into(),
            ));
            OK
        }
        Err(e) => {
            out.write(None);
            read_error(&e, err)
        }
    }
}

/// Reads and resolves a mission from documents in memory.
///
/// # Arguments
///
/// * `docs` - The documents, with their names, in the order they build
///            on one another.
/// * `out`  - Where the mission goes, to free with
///            `xtce_dyn_mission_free`; NULL on failure.
/// * `err`  - Where why it couldn't be read goes on failure, to free with
///            `xtce_dyn_read_error_free`, or NULL; NULL on success.
///
/// # Returns
///
/// Success, `XTCE_DYN_STATUS_ARGUMENT` for a name that isn't UTF-8, or
/// `XTCE_DYN_STATUS_READ`.
#[ffi_export]
pub fn xtce_dyn_mission_read(
    docs: c_slice::Ref<'_, xtce_dyn_document<'_>>,
    out: Out<'_, Option<repr_c::Box<xtce_dyn_mission>>>,
    err: Option<Out<'_, Option<repr_c::Box<xtce_dyn_read_error>>>>,
) -> xtce_dyn_result {
    guard(move || {
        let err = cleared(err);
        read(docs, &Options::default(), out, err)
    })
}

/// Reads and resolves a mission from documents in memory, resolving what
/// XTCE leaves open as `--resolve-open` does.
///
/// # Arguments
///
/// * `docs`    - The documents, with their names, in the order they
///               build on one another.
/// * `resolve` - A `--resolve-open` value: a comma-separated list of
///               `issue:resolution`, or NULL for the defaults; an empty
///               value or item is refused.
/// * `out`     - Where the mission goes, to free with
///               `xtce_dyn_mission_free`; NULL on failure.
/// * `err`     - Where why it couldn't be read goes on failure, to free
///               with `xtce_dyn_read_error_free`, or NULL; NULL on
///               success.
///
/// # Returns
///
/// Success, `XTCE_DYN_STATUS_ARGUMENT` for a resolution that isn't
/// known, or `XTCE_DYN_STATUS_READ`.
#[ffi_export]
pub fn xtce_dyn_mission_read_resolved(
    docs: c_slice::Ref<'_, xtce_dyn_document<'_>>,
    resolve: Option<char_p::Ref<'_>>,
    out: Out<'_, Option<repr_c::Box<xtce_dyn_mission>>>,
    err: Option<Out<'_, Option<repr_c::Box<xtce_dyn_read_error>>>>,
) -> xtce_dyn_result {
    xtce_dyn_mission_read_opts(docs, resolve, 0, out, err)
}

/// Reads and resolves a mission from documents in memory, with the
/// designations its setup makes.
///
/// # Arguments
///
/// * `docs`    - The documents, with their names, in the order they
///               build on one another.
/// * `resolve` - A `--resolve-open` value: a comma-separated list of
///               `issue:resolution`, or NULL for the defaults; an empty
///               value or item is refused.
/// * `flags`   - `XTCE_DYN_DYNAMIC_ALLOCATIONS`, or 0 for none.
/// * `out`     - Where the mission goes, to free with
///               `xtce_dyn_mission_free`; NULL on failure.
/// * `err`     - Where why it couldn't be read goes on failure, to free
///               with `xtce_dyn_read_error_free`, or NULL; NULL on
///               success.
///
/// # Returns
///
/// Success, `XTCE_DYN_STATUS_ARGUMENT` for a resolution or flag that
/// isn't known, or `XTCE_DYN_STATUS_READ`.
#[ffi_export]
pub fn xtce_dyn_mission_read_opts(
    docs: c_slice::Ref<'_, xtce_dyn_document<'_>>,
    resolve: Option<char_p::Ref<'_>>,
    flags: u32,
    out: Out<'_, Option<repr_c::Box<xtce_dyn_mission>>>,
    err: Option<Out<'_, Option<repr_c::Box<xtce_dyn_read_error>>>>,
) -> xtce_dyn_result {
    xtce_dyn_mission_read_leap(docs, resolve, flags, None, out, err)
}

/// Gives a C string argument's text.
///
/// # Arguments
///
/// * `s` - The string, or NULL.
///
/// # Returns
///
/// Its text, empty for NULL; `None` if it isn't UTF-8.
fn c_text<'s>(s: Option<char_p::Ref<'s>>) -> Option<&'s str> {
    match s {
        None => Some(""),
        Some(r) => std::str::from_utf8(r.to_bytes()).ok(),
    }
}

/// Reads and resolves a mission from documents in memory, with the
/// designations its setup makes and the leap seconds that a date and
/// time written for a time counted from the TAI, GPS or J2000 epochs is
/// converted with.
///
/// # Arguments
///
/// * `docs`    - The documents, with their names, in the order they
///               build on one another.
/// * `resolve` - A `--resolve-open` value: a comma-separated list of
///               `issue:resolution`, or NULL for the defaults; an empty
///               value or item is refused.
/// * `flags`   - `XTCE_DYN_DYNAMIC_ALLOCATIONS`, or 0 for none.
/// * `leap`    - The text of a leap-seconds.list, as the IERS, NIST and
///               IANA publish it, or NULL for the table built in.
/// * `out`     - Where the mission goes, to free with
///               `xtce_dyn_mission_free`; NULL on failure.
/// * `err`     - Where why it couldn't be read goes on failure, to free
///               with `xtce_dyn_read_error_free`, or NULL; NULL on
///               success.
///
/// # Returns
///
/// Success, `XTCE_DYN_STATUS_ARGUMENT` for a resolution or flag that
/// isn't known or a leap-seconds.list that isn't usable, or
/// `XTCE_DYN_STATUS_READ`.
#[ffi_export]
pub fn xtce_dyn_mission_read_leap(
    docs: c_slice::Ref<'_, xtce_dyn_document<'_>>,
    resolve: Option<char_p::Ref<'_>>,
    flags: u32,
    leap: Option<char_p::Ref<'_>>,
    out: Out<'_, Option<repr_c::Box<xtce_dyn_mission>>>,
    err: Option<Out<'_, Option<repr_c::Box<xtce_dyn_read_error>>>>,
) -> xtce_dyn_result {
    xtce_dyn_mission_read_match(docs, resolve, None, flags, leap, out, err)
}

/// Reads and resolves a mission from documents in memory, as
/// `xtce_dyn_mission_read_leap` does, copying the departures from XTCE
/// another implementation makes that a `--match-implementation` value
/// names.
///
/// # Arguments
///
/// * `docs`    - The documents, with their names, in the order they
///               build on one another.
/// * `resolve` - A `--resolve-open` value: a comma-separated list of
///               `issue:resolution`, or NULL for the defaults; an empty
///               value or item is refused.
/// * `matched` - A `--match-implementation` value: a comma-separated list
///               of `departure:implementation`, or NULL for none.
/// * `flags`   - `XTCE_DYN_DYNAMIC_ALLOCATIONS`, or 0 for none.
/// * `leap`    - The text of a leap-seconds.list, as the IERS, NIST and
///               IANA publish it, or NULL for the table built in.
/// * `out`     - Where the mission goes, to free with
///               `xtce_dyn_mission_free`; NULL on failure.
/// * `err`     - Where why it couldn't be read goes on failure, to free
///               with `xtce_dyn_read_error_free`, or NULL; NULL on
///               success.
///
/// # Returns
///
/// Success, `XTCE_DYN_STATUS_ARGUMENT` for a resolution, departure or
/// flag that isn't known, a name that isn't UTF-8 or a leap-seconds.list
/// that isn't usable, or `XTCE_DYN_STATUS_READ`.
#[ffi_export]
pub fn xtce_dyn_mission_read_match(
    docs: c_slice::Ref<'_, xtce_dyn_document<'_>>,
    resolve: Option<char_p::Ref<'_>>,
    matched: Option<char_p::Ref<'_>>,
    flags: u32,
    leap: Option<char_p::Ref<'_>>,
    out: Out<'_, Option<repr_c::Box<xtce_dyn_mission>>>,
    err: Option<Out<'_, Option<repr_c::Box<xtce_dyn_read_error>>>>,
) -> xtce_dyn_result {
    xtce_dyn_mission_read_allow(
        docs, resolve, matched, None, flags, leap, out, err,
    )
}

/// Clears where a read error goes, so that it is NULL unless reading
/// fails.
///
/// # Arguments
///
/// * `err` - Where it goes, or `None`.
///
/// # Returns
///
/// Where it goes, NULL there now.
fn cleared(
    err: Option<Out<'_, Option<repr_c::Box<xtce_dyn_read_error>>>>,
) -> Option<Out<'_, Option<repr_c::Box<xtce_dyn_read_error>>>> {
    err.map(|mut e| {
        e.reborrow().write(None);
        e
    })
}

/// Reads and resolves a mission from documents in memory, as
/// `xtce_dyn_mission_read_match` does, with the kinds of behaviour an
/// `--allow-behaviour` value allows.
///
/// # Arguments
///
/// * `docs`    - The documents, with their names, in the order they
///               build on one another.
/// * `resolve` - A `--resolve-open` value: a comma-separated list of
///               `issue:resolution`, or NULL for the defaults; an empty
///               value or item is refused.
/// * `matched` - A `--match-implementation` value: a comma-separated list
///               of `departure:implementation`, or NULL for none.
/// * `allowed` - An `--allow-behaviour` value: a comma-separated list of
///               kinds of behaviour, or `all`, or NULL for none; an empty
///               value or item is refused.
/// * `flags`   - `XTCE_DYN_DYNAMIC_ALLOCATIONS`, or 0 for none.
/// * `leap`    - The text of a leap-seconds.list, as the IERS, NIST and
///               IANA publish it, or NULL for the table built in.
/// * `out`     - Where the mission goes, to free with
///               `xtce_dyn_mission_free`; NULL on failure.
/// * `err`     - Where why it couldn't be read goes on failure, to free
///               with `xtce_dyn_read_error_free`, or NULL; NULL on
///               success.
///
/// # Returns
///
/// Success, `XTCE_DYN_STATUS_ARGUMENT` for a resolution, departure, kind
/// of behaviour (`XTCE_DYN_ERROR_ALLOW`) or flag that isn't known, a name
/// that isn't UTF-8 or a leap-seconds.list that isn't usable, or
/// `XTCE_DYN_STATUS_READ`.
#[ffi_export]
pub fn xtce_dyn_mission_read_allow(
    docs: c_slice::Ref<'_, xtce_dyn_document<'_>>,
    resolve: Option<char_p::Ref<'_>>,
    matched: Option<char_p::Ref<'_>>,
    allowed: Option<char_p::Ref<'_>>,
    flags: u32,
    leap: Option<char_p::Ref<'_>>,
    out: Out<'_, Option<repr_c::Box<xtce_dyn_mission>>>,
    err: Option<Out<'_, Option<repr_c::Box<xtce_dyn_read_error>>>>,
) -> xtce_dyn_result {
    xtce_dyn_mission_read_schema(
        docs, resolve, matched, allowed, flags, leap, None, out, err,
    )
}

/// Reads and resolves a mission from documents in memory, as
/// `xtce_dyn_mission_read_allow` does, looking for OMG's XTCE schema,
/// which each document is checked against before it is read, first in a
/// directory of the caller's, as `--schema-dir` names one.
///
/// # Arguments
///
/// * `docs`       - The documents, with their names, in the order they
///                  build on one another.
/// * `resolve`    - A `--resolve-open` value: a comma-separated list of
///                  `issue:resolution`, or NULL for the defaults; an
///                  empty value or item is refused.
/// * `matched`    - A `--match-implementation` value: a comma-separated
///                  list of `departure:implementation`, or NULL for none.
/// * `allowed`    - An `--allow-behaviour` value: a comma-separated list
///                  of kinds of behaviour, or `all`, or NULL for none; an
///                  empty value or item is refused.
/// * `flags`      - `XTCE_DYN_DYNAMIC_ALLOCATIONS`, or 0 for none.
/// * `leap`       - The text of a leap-seconds.list, as the IERS, NIST
///                  and IANA publish it, or NULL for the table built in.
/// * `schema_dir` - The directory to look for the schema in first, as
///                  `xtce-1.3.xsd`, before the user's data directory and
///                  a checkout's `references/`, or NULL to look only
///                  there.
/// * `out`        - Where the mission goes, to free with
///                  `xtce_dyn_mission_free`; NULL on failure.
/// * `err`        - Where why it couldn't be read goes on failure, to
///                  free with `xtce_dyn_read_error_free`, or NULL; NULL
///                  on success.
///
/// # Returns
///
/// Success, `XTCE_DYN_STATUS_ARGUMENT` for a resolution, departure, kind
/// of behaviour (`XTCE_DYN_ERROR_ALLOW`) or flag that isn't known, a name
/// or directory that isn't UTF-8 or a leap-seconds.list that isn't
/// usable, or `XTCE_DYN_STATUS_READ`, which a document the schema
/// doesn't allow, or a schema that isn't on this machine, gives.
#[ffi_export]
pub fn xtce_dyn_mission_read_schema(
    docs: c_slice::Ref<'_, xtce_dyn_document<'_>>,
    resolve: Option<char_p::Ref<'_>>,
    matched: Option<char_p::Ref<'_>>,
    allowed: Option<char_p::Ref<'_>>,
    flags: u32,
    leap: Option<char_p::Ref<'_>>,
    schema_dir: Option<char_p::Ref<'_>>,
    out: Out<'_, Option<repr_c::Box<xtce_dyn_mission>>>,
    err: Option<Out<'_, Option<repr_c::Box<xtce_dyn_read_error>>>>,
) -> xtce_dyn_result {
    xtce_dyn_mission_read_table(
        docs,
        resolve,
        matched,
        allowed,
        flags,
        leap,
        schema_dir,
        None,
        XTCE_DYN_HISTORY_DEPTH,
        out,
        err,
    )
}

/// The room, in bytes, a program states for a session variable's string
/// or binary value: a parameter whose type has no data encoding, which
/// no packet holds, and whose value nothing else bounds.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct xtce_dyn_session_room<'a> {
    /// The parameter's path, such as `/S/Name`, as UTF-8.
    pub path: char_p::Ref<'a>,
    /// The room, in bytes; a string's in bytes of UTF-8.
    pub bytes: usize,
}

/// Reads and resolves a mission from documents in memory, as
/// `xtce_dyn_mission_read_schema` does, with the room of each session
/// variable's string or binary value that nothing else bounds, and how
/// many values before the latest a current value table keeps.
///
/// # Arguments
///
/// * `docs`          - The documents, with their names, in the order
///                     they build on one another.
/// * `resolve`       - A `--resolve-open` value: a comma-separated list
///                     of `issue:resolution`, or NULL for the defaults;
///                     an empty value or item is refused.
/// * `matched`       - A `--match-implementation` value: a
///                     comma-separated list of
///                     `departure:implementation`, or NULL for none.
/// * `allowed`       - An `--allow-behaviour` value: a comma-separated
///                     list of kinds of behaviour, or `all`, or NULL for
///                     none; an empty value or item is refused.
/// * `flags`         - `XTCE_DYN_DYNAMIC_ALLOCATIONS`, or 0 for none.
/// * `leap`          - The text of a leap-seconds.list, as the IERS,
///                     NIST and IANA publish it, or NULL for the table
///                     built in.
/// * `schema_dir`    - The directory to look for the schema in first, as
///                     `xtce_dyn_mission_read_schema` takes it, or NULL.
/// * `rooms`         - The room of each session variable's string or
///                     binary value that its type doesn't bound, by its
///                     parameter's path, or NULL for none. Such a
///                     value takes its room, in order, from its type's
///                     SizeRangeInCharacters `maxInclusive` under
///                     `--resolve-open size-range:characters`, four
///                     bytes a character;
///                     from the room given here; or, with
///                     `XTCE_DYN_DYNAMIC_ALLOCATIONS`, from nothing,
///                     starting empty and growing. Without any, the
///                     mission is refused, naming each such parameter; a
///                     path that names no parameter, or one whose value
///                     takes its room from elsewhere, is refused too.
/// * `history_depth` - The most values before the latest a condition may
///                     read from a current value table by a negative
///                     `instance`; `XTCE_DYN_HISTORY_DEPTH` is the
///                     default the other read functions use. A document
///                     that reaches further is refused.
/// * `out`           - Where the mission goes, to free with
///                     `xtce_dyn_mission_free`; NULL on failure.
/// * `err`           - Where why it couldn't be read goes on failure, to
///                     free with `xtce_dyn_read_error_free`, or NULL;
///                     NULL on success.
///
/// # Returns
///
/// As `xtce_dyn_mission_read_schema`'s, and `XTCE_DYN_STATUS_ARGUMENT`
/// for a room's path that isn't UTF-8 (`XTCE_DYN_ERROR_NOT_UTF8`) or that
/// an earlier room names (`XTCE_DYN_ERROR_ROOM_TWICE`).
#[ffi_export]
pub fn xtce_dyn_mission_read_table(
    docs: c_slice::Ref<'_, xtce_dyn_document<'_>>,
    resolve: Option<char_p::Ref<'_>>,
    matched: Option<char_p::Ref<'_>>,
    allowed: Option<char_p::Ref<'_>>,
    flags: u32,
    leap: Option<char_p::Ref<'_>>,
    schema_dir: Option<char_p::Ref<'_>>,
    rooms: Option<c_slice::Ref<'_, xtce_dyn_session_room<'_>>>,
    history_depth: u32,
    out: Out<'_, Option<repr_c::Box<xtce_dyn_mission>>>,
    err: Option<Out<'_, Option<repr_c::Box<xtce_dyn_read_error>>>>,
) -> xtce_dyn_result {
    guard(move || {
        let err = cleared(err);
        let mut session_room = std::collections::BTreeMap::new();
        let rooms = rooms.as_ref().map_or(&[][..], |r| r.as_slice());
        for (i, r) in rooms.iter().enumerate() {
            let Ok(path) = std::str::from_utf8(r.path.to_bytes()) else {
                out.write(None);
                explain(
                    err,
                    argument(&format!(
                        "the path of room {i} (counted from 0) isn't UTF-8"
                    )),
                );
                return fail(XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_ERROR_NOT_UTF8);
            };
            if session_room.insert(path.to_string(), r.bytes).is_some() {
                out.write(None);
                explain(
                    err,
                    argument(&format!(
                        "room {i} (counted from 0) names parameter {path}, \
                         which an earlier room names too: give each \
                         parameter's room once"
                    )),
                );
                return xtce_dyn_result {
                    n: i,
                    ..fail(XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_ERROR_ROOM_TWICE)
                };
            }
        }
        if flags & !XTCE_DYN_DYNAMIC_ALLOCATIONS != 0 {
            out.write(None);
            return fail(XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_ERROR_FLAGS);
        }
        // NULL gives the defaults; an empty value is refused, as
        // --resolve-open and --match-implementation refuse one.
        let given = resolve.is_some();
        let match_given = matched.is_some();
        let allow_given = allowed.is_some();
        let dir_given = schema_dir.is_some();
        let (Some(spec), Some(list), Some(departs), Some(kinds), Some(dir)) = (
            c_text(resolve),
            c_text(leap),
            c_text(matched),
            c_text(allowed),
            c_text(schema_dir),
        ) else {
            out.write(None);
            return fail(XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_ERROR_NOT_UTF8);
        };
        let mut resolve = match Resolutions::parse(given.then_some(spec)) {
            Ok(r) => r,
            Err(e) => {
                out.write(None);
                explain(err, e.reason().clone());
                return fail(XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_ERROR_RESOLVE);
            }
        };
        if let Err(e) =
            resolve.match_implementations(match_given.then_some(departs))
        {
            out.write(None);
            explain(err, e.reason().clone());
            return fail(XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_ERROR_MATCH);
        }
        resolve.set_schema_dir(dir_given.then(|| dir.into()));
        let allow_behaviour = match Allowed::parse(allow_given.then_some(kinds))
        {
            Ok(a) => a,
            Err(e) => {
                out.write(None);
                explain(err, e.reason().clone());
                return fail(XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_ERROR_ALLOW);
            }
        };
        let leap_seconds = if leap.is_none() {
            LeapTable::default()
        } else {
            match LeapTable::from_list(list) {
                Ok(t) => t,
                Err(e) => {
                    out.write(None);
                    explain(err, argument(&e));
                    return fail(XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_ERROR_LEAP);
                }
            }
        };
        let opts = Options {
            resolve,
            dynamic_allocations: flags & XTCE_DYN_DYNAMIC_ALLOCATIONS != 0,
            leap_seconds,
            // This library is built with the behaviour feature, which
            // evaluates every kind whatever is allowed; the kinds are
            // kept for a build without it.
            allow_behaviour,
            session_room,
            history_depth,
        };
        read(docs, &opts, out, err)
    })
}

/// Gives the number of issues a read error holds.
///
/// # Arguments
///
/// * `e` - The read error.
///
/// # Returns
///
/// The number, at least 1.
#[ffi_export]
pub fn xtce_dyn_read_error_issues(e: &xtce_dyn_read_error) -> usize {
    e.r.issues().len()
}

/// Gives the issue of a read error at a place.
///
/// # Arguments
///
/// * `e`     - The read error.
/// * `index` - The issue's place, from 0.
///
/// # Returns
///
/// The issue, or `None` past the last.
fn issue_at(e: &xtce_dyn_read_error, index: usize) -> Option<&Issue> {
    e.r.issues().get(index)
}

/// Gives where an issue of a read error is.
///
/// # Arguments
///
/// * `e`     - The read error.
/// * `index` - The issue's place, from 0; the result's place is issue 0.
/// * `out`   - Where its document, line and column go.
///
/// # Returns
///
/// Success, or `XTCE_DYN_STATUS_ARGUMENT` and `XTCE_DYN_ERROR_NO_ISSUE`
/// past the last issue, when nothing is written.
#[ffi_export]
pub fn xtce_dyn_read_error_issue(
    e: &xtce_dyn_read_error,
    index: usize,
    out: Out<'_, xtce_dyn_issue>,
) -> xtce_dyn_result {
    match issue_at(e, index) {
        Some(i) => {
            out.write(issue_of(Some(i)));
            OK
        }
        None => fail(XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_ERROR_NO_ISSUE),
    }
}

/// Writes the name of the file an issue of a read error is in into a
/// buffer, as `snprintf` does: the document's name, or for a place in a
/// file an `xi:include` put in place, that file's; empty for an issue in
/// no one document.
///
/// # Arguments
///
/// * `e`     - The read error.
/// * `index` - The issue's place, from 0.
/// * `buf`   - Where the name goes.
/// * `len`   - Where the bytes the whole name takes go, without its NUL,
///             or NULL.
///
/// # Returns
///
/// Success, or `XTCE_DYN_STATUS_ARGUMENT` and `XTCE_DYN_ERROR_NO_ISSUE`
/// past the last issue, when nothing is written.
#[ffi_export]
pub fn xtce_dyn_read_error_name(
    e: &xtce_dyn_read_error,
    index: usize,
    buf: c_slice::Mut<'_, u8>,
    len: Option<&mut usize>,
) -> xtce_dyn_result {
    match issue_at(e, index) {
        Some(i) => {
            let name = i.location.as_ref().map_or("", |l| l.name.as_str());
            tell(Told::new(buf, len), &name);
            OK
        }
        None => fail(XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_ERROR_NO_ISSUE),
    }
}

/// Writes what an issue of a read error says into a buffer, as `snprintf`
/// does, without where it is. A setting that would relax a refusal is
/// named as this library's argument, such as `the resolve argument
/// "xinclude:xml"`.
///
/// # Arguments
///
/// * `e`     - The read error.
/// * `index` - The issue's place, from 0.
/// * `buf`   - Where the text goes.
/// * `len`   - Where the bytes the whole text takes go, without its NUL,
///             or NULL.
///
/// # Returns
///
/// Success, or `XTCE_DYN_STATUS_ARGUMENT` and `XTCE_DYN_ERROR_NO_ISSUE`
/// past the last issue, when nothing is written.
#[ffi_export]
pub fn xtce_dyn_read_error_message(
    e: &xtce_dyn_read_error,
    index: usize,
    buf: c_slice::Mut<'_, u8>,
    len: Option<&mut usize>,
) -> xtce_dyn_result {
    match issue_at(e, index) {
        Some(i) => {
            tell(Told::new(buf, len), &render(&i.message, Spelling::C));
            OK
        }
        None => fail(XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_ERROR_NO_ISSUE),
    }
}

/// Writes the whole of what a read error says into a buffer, as
/// `snprintf` does: each issue, `NAME: LINE:COLUMN: MESSAGE` with as much
/// of its place as is known, under a heading where there are several,
/// naming settings as `xtce_dyn_read_error_message` does.
///
/// # Arguments
///
/// * `e`   - The read error.
/// * `buf` - Where the text goes.
/// * `len` - Where the bytes the whole text takes go, without its NUL, or
///           NULL.
///
/// # Returns
///
/// Success.
#[ffi_export]
pub fn xtce_dyn_read_error_text(
    e: &xtce_dyn_read_error,
    buf: c_slice::Mut<'_, u8>,
    len: Option<&mut usize>,
) -> xtce_dyn_result {
    tell(Told::new(buf, len), &e.r.render(Spelling::C));
    OK
}

/// Frees a read error.
///
/// # Arguments
///
/// * `e` - The read error, or NULL.
#[ffi_export]
pub fn xtce_dyn_read_error_free(e: Option<repr_c::Box<xtce_dyn_read_error>>) {
    drop(e);
}

/// Frees a mission; its streams keep what they need until they are
/// freed.
///
/// # Arguments
///
/// * `m` - The mission, or NULL.
#[ffi_export]
pub fn xtce_dyn_mission_free(m: Option<repr_c::Box<xtce_dyn_mission>>) {
    drop(m);
}

/// Gives a mission's digest, as xtce-digest computes it.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `out` - Where its 32 bytes go; nothing is written if it is smaller.
#[ffi_export]
pub fn xtce_dyn_mission_digest(
    m: &xtce_dyn_mission,
    out: c_slice::Mut<'_, u8>,
) {
    let d = m.m.digest();
    if let Some(o) = out.as_slice().get_mut(..d.len()) {
        o.copy_from_slice(&d);
    }
}

/// Gives the mission's top SpaceSystem.
///
/// # Arguments
///
/// * `m` - The mission.
///
/// # Returns
///
/// Its handle.
#[ffi_export]
pub fn xtce_dyn_top(m: &xtce_dyn_mission) -> xtce_dyn_space {
    c_space(m.m.top())
}

/// Gives the Rust handle of a SpaceSystem.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `h` - The handle.
///
/// # Returns
///
/// It, or `None` if it isn't the mission's.
fn space(m: &Mission, h: xtce_dyn_space) -> Option<SpaceSystemId> {
    m.space_system_from_raw(h.mission, h.index)
}

/// Gives the Rust handle of a node.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `h` - The handle.
///
/// # Returns
///
/// It, or `None` if it isn't the mission's.
fn node(m: &Mission, h: xtce_dyn_node) -> Option<NodeId> {
    m.node_from_raw(h.mission, h.index)
}

/// Gives the Rust handle of a slot.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `h` - The handle.
///
/// # Returns
///
/// It, or `None` if it isn't the mission's.
fn slot(m: &Mission, h: xtce_dyn_slot) -> Option<SlotId> {
    m.slot_from_raw(h.mission, h.index)
}

/// Gives the type a C handle stands for.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `h` - The handle.
///
/// # Returns
///
/// The type, or `None` if the handle isn't the mission's.
fn ty(m: &Mission, h: xtce_dyn_type) -> Option<Type> {
    m.type_from_raw(h.mission, h.index).map(|t| m.type_of(t))
}

/// Gives a SpaceSystem's C handle.
///
/// # Arguments
///
/// * `h` - The Rust handle.
///
/// # Returns
///
/// The C handle.
fn c_space(h: SpaceSystemId) -> xtce_dyn_space {
    let (mission, index) = Mission::space_system_raw(h);
    xtce_dyn_space { mission, index }
}

/// Gives a node's C handle.
///
/// # Arguments
///
/// * `n` - The Rust handle.
///
/// # Returns
///
/// The C handle.
fn c_node(n: NodeId) -> xtce_dyn_node {
    let (mission, index) = Mission::node_raw(n);
    xtce_dyn_node { mission, index }
}

/// Gives a slot's C handle.
///
/// # Arguments
///
/// * `s` - The Rust handle.
///
/// # Returns
///
/// The C handle.
fn c_slot(s: SlotId) -> xtce_dyn_slot {
    let (mission, index) = Mission::slot_raw(s);
    xtce_dyn_slot { mission, index }
}

/// Gives a run of slots' C handle.
///
/// # Arguments
///
/// * `s` - The Rust handle.
///
/// # Returns
///
/// The C handle.
fn c_slots(s: Slots) -> xtce_dyn_slots {
    let (mission, first, count) = Mission::slots_raw(s);
    xtce_dyn_slots {
        mission,
        first,
        count,
    }
}

/// Gives a type's C handle.
///
/// # Arguments
///
/// * `t` - The type.
///
/// # Returns
///
/// The C handle.
fn c_type(t: &Type) -> xtce_dyn_type {
    let (mission, index) = Mission::type_raw(t.id());
    xtce_dyn_type { mission, index }
}

/// Runs a lookup and writes what it finds.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `out` - Where the handle goes, or `None` for C's NULL.
/// * `why` - Where the whole message goes on failure.
/// * `f`   - The lookup.
///
/// # Returns
///
/// Success, or the failure's result.
fn lookup<T>(
    m: &Mission,
    out: Option<&mut T>,
    why: Told<'_>,
    f: impl FnOnce() -> Result<T, Missed>,
) -> xtce_dyn_result {
    guard(|| {
        let r = match out {
            None => Err(Missed::Code(NULL)),
            Some(out) => f().map(|h| *out = h),
        };
        match r {
            Ok(()) => {
                tell_bytes(why, b"");
                OK
            }
            Err(e) => missed(m, e, why),
        }
    })
}

/// Why a lookup failed: a result of its own, or what the codec found.
enum Missed {
    /// A failure the result says all of.
    Code(xtce_dyn_result),
    /// Nothing usable found: the path, and the places tried.
    Look(LookupError),
}

impl From<xtce_dyn_result> for Missed {
    fn from(r: xtce_dyn_result) -> Self {
        Missed::Code(r)
    }
}

/// A result's message, as `xtce_dyn_describe` writes it.
struct Said<'a> {
    /// The result.
    r: &'a xtce_dyn_result,
    /// The mission the call was given.
    m: Option<&'a Mission>,
}

impl fmt::Display for Said<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        describe(self.r, self.m, None, f)
    }
}

/// Gives the result of a failed lookup, writing the whole message where
/// the caller asked for it: the path and the places tried, for what the
/// codec didn't find.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `e`   - Why it failed.
/// * `why` - Where the message goes.
///
/// # Returns
///
/// The result.
fn missed(m: &Mission, e: Missed, why: Told<'_>) -> xtce_dyn_result {
    match e {
        Missed::Code(r) => {
            tell(why, &Said { r: &r, m: Some(m) });
            r
        }
        Missed::Look(l) => {
            tell(why, &l.render(Spelling::C));
            looked(l)
        }
    }
}

/// Gives the result of a lookup that found nothing it could use.
///
/// # Arguments
///
/// * `e` - Why.
///
/// # Returns
///
/// The result, of `XTCE_DYN_STATUS_LOOKUP`.
fn looked(e: LookupError) -> xtce_dyn_result {
    lookup_error(XTCE_DYN_STATUS_LOOKUP, &e)
}

/// A NULL argument that may not be.
const NULL: xtce_dyn_result =
    fail(XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_ERROR_NULL);
/// A handle that isn't the mission's.
const FOREIGN: xtce_dyn_result =
    fail(XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_ERROR_FOREIGN);
/// A lookup from a handle that isn't the mission's.
const LOOK_FOREIGN: xtce_dyn_result =
    fail(XTCE_DYN_STATUS_LOOKUP, XTCE_DYN_ERROR_FOREIGN);
/// A lookup of a path that is NULL or not UTF-8.
const LOOK_BAD_PATH: xtce_dyn_result =
    fail(XTCE_DYN_STATUS_LOOKUP, XTCE_DYN_ERROR_BAD_PATH);
/// A lookup of a name that is NULL or not UTF-8.
const LOOK_BAD_NAME: xtce_dyn_result =
    fail(XTCE_DYN_STATUS_LOOKUP, XTCE_DYN_ERROR_BAD_NAME);

/// Looks a SpaceSystem up from a base.
///
/// # Arguments
///
/// * `m`       - The mission.
/// * `base`    - The SpaceSystem the path is relative to.
/// * `path`    - The path, NUL-terminated.
/// * `out`     - Where the handle goes.
/// * `why`     - Where the whole message goes on failure, naming the path and
///               the places tried.
/// * `why_len` - Where the bytes the message takes go, or NULL.
///
/// # Returns
///
/// Success, or `XTCE_DYN_STATUS_LOOKUP`.
#[ffi_export]
pub fn xtce_dyn_space_system(
    m: &xtce_dyn_mission,
    base: xtce_dyn_space,
    path: Option<char_p::Ref<'_>>,
    out: Option<&mut xtce_dyn_space>,
    why: c_slice::Mut<'_, u8>,
    why_len: Option<&mut usize>,
) -> xtce_dyn_result {
    lookup(&m.m, out, Told::new(why, why_len), || {
        let b = space(&m.m, base).ok_or(LOOK_FOREIGN)?;
        let p = text(path).ok_or(LOOK_BAD_PATH)?;
        m.m.space_system(b, p).map(c_space).map_err(Missed::Look)
    })
}

/// Looks a container up from a base.
///
/// # Arguments
///
/// * `m`       - The mission.
/// * `base`    - The SpaceSystem the path is relative to.
/// * `path`    - The path, NUL-terminated.
/// * `out`     - Where the handle goes.
/// * `why`     - Where the whole message goes on failure, naming the path and
///               the places tried.
/// * `why_len` - Where the bytes the message takes go, or NULL.
///
/// # Returns
///
/// Success, or `XTCE_DYN_STATUS_LOOKUP`.
#[ffi_export]
pub fn xtce_dyn_container(
    m: &xtce_dyn_mission,
    base: xtce_dyn_space,
    path: Option<char_p::Ref<'_>>,
    out: Option<&mut xtce_dyn_node>,
    why: c_slice::Mut<'_, u8>,
    why_len: Option<&mut usize>,
) -> xtce_dyn_result {
    lookup(&m.m, out, Told::new(why, why_len), || {
        let b = space(&m.m, base).ok_or(LOOK_FOREIGN)?;
        let p = text(path).ok_or(LOOK_BAD_PATH)?;
        m.m.container(b, p).map(c_node).map_err(Missed::Look)
    })
}

/// Looks a meta-command up from a base.
///
/// # Arguments
///
/// * `m`       - The mission.
/// * `base`    - The SpaceSystem the path is relative to.
/// * `path`    - The path, NUL-terminated.
/// * `out`     - Where the handle goes.
/// * `why`     - Where the whole message goes on failure, naming the path and
///               the places tried.
/// * `why_len` - Where the bytes the message takes go, or NULL.
///
/// # Returns
///
/// Success, or `XTCE_DYN_STATUS_LOOKUP`.
#[ffi_export]
pub fn xtce_dyn_meta_command(
    m: &xtce_dyn_mission,
    base: xtce_dyn_space,
    path: Option<char_p::Ref<'_>>,
    out: Option<&mut xtce_dyn_node>,
    why: c_slice::Mut<'_, u8>,
    why_len: Option<&mut usize>,
) -> xtce_dyn_result {
    lookup(&m.m, out, Told::new(why, why_len), || {
        let b = space(&m.m, base).ok_or(LOOK_FOREIGN)?;
        let p = text(path).ok_or(LOOK_BAD_PATH)?;
        m.m.meta_command(b, p).map(c_node).map_err(Missed::Look)
    })
}

/// Looks a parameter's slot up from a base.
///
/// # Arguments
///
/// * `m`       - The mission.
/// * `base`    - The SpaceSystem the path is relative to.
/// * `path`    - The path, NUL-terminated, to a scalar.
/// * `out`     - Where the handle goes.
/// * `why`     - Where the whole message goes on failure, naming the path and
///               the places tried.
/// * `why_len` - Where the bytes the message takes go, or NULL.
///
/// # Returns
///
/// Success, or `XTCE_DYN_STATUS_LOOKUP`.
#[ffi_export]
pub fn xtce_dyn_parameter(
    m: &xtce_dyn_mission,
    base: xtce_dyn_space,
    path: Option<char_p::Ref<'_>>,
    out: Option<&mut xtce_dyn_slot>,
    why: c_slice::Mut<'_, u8>,
    why_len: Option<&mut usize>,
) -> xtce_dyn_result {
    lookup(&m.m, out, Told::new(why, why_len), || {
        let b = space(&m.m, base).ok_or(LOOK_FOREIGN)?;
        let p = text(path).ok_or(LOOK_BAD_PATH)?;
        m.m.parameter(b, p).map(c_slot).map_err(Missed::Look)
    })
}

/// Looks the slots of a parameter's whole value up from a base.
///
/// # Arguments
///
/// * `m`       - The mission.
/// * `base`    - The SpaceSystem the path is relative to.
/// * `path`    - The path, NUL-terminated.
/// * `out`     - Where the slots go.
/// * `why`     - Where the whole message goes on failure, naming the path and
///               the places tried.
/// * `why_len` - Where the bytes the message takes go, or NULL.
///
/// # Returns
///
/// Success, or `XTCE_DYN_STATUS_LOOKUP`.
#[ffi_export]
pub fn xtce_dyn_parameter_slots(
    m: &xtce_dyn_mission,
    base: xtce_dyn_space,
    path: Option<char_p::Ref<'_>>,
    out: Option<&mut xtce_dyn_slots>,
    why: c_slice::Mut<'_, u8>,
    why_len: Option<&mut usize>,
) -> xtce_dyn_result {
    lookup(&m.m, out, Told::new(why, why_len), || {
        let b = space(&m.m, base).ok_or(LOOK_FOREIGN)?;
        let p = text(path).ok_or(LOOK_BAD_PATH)?;
        m.m.parameter_slots(b, p).map(c_slots).map_err(Missed::Look)
    })
}

/// Looks an argument's slot of a meta-command up.
///
/// # Arguments
///
/// * `m`       - The mission.
/// * `n`       - The meta-command.
/// * `name`    - The argument's name, NUL-terminated, to a scalar.
/// * `out`     - Where the handle goes.
/// * `why`     - Where the whole message goes on failure, naming the path and
///               the places tried.
/// * `why_len` - Where the bytes the message takes go, or NULL.
///
/// # Returns
///
/// Success, or `XTCE_DYN_STATUS_LOOKUP`.
#[ffi_export]
pub fn xtce_dyn_argument(
    m: &xtce_dyn_mission,
    n: xtce_dyn_node,
    name: Option<char_p::Ref<'_>>,
    out: Option<&mut xtce_dyn_slot>,
    why: c_slice::Mut<'_, u8>,
    why_len: Option<&mut usize>,
) -> xtce_dyn_result {
    lookup(&m.m, out, Told::new(why, why_len), || {
        let n = node(&m.m, n).ok_or(LOOK_FOREIGN)?;
        let p = text(name).ok_or(LOOK_BAD_NAME)?;
        m.m.argument(n, p).map(c_slot).map_err(Missed::Look)
    })
}

/// Looks the slots of an argument's whole value of a meta-command up.
///
/// # Arguments
///
/// * `m`       - The mission.
/// * `n`       - The meta-command.
/// * `name`    - The argument's name, NUL-terminated.
/// * `out`     - Where the slots go.
/// * `why`     - Where the whole message goes on failure, naming the path and
///               the places tried.
/// * `why_len` - Where the bytes the message takes go, or NULL.
///
/// # Returns
///
/// Success, or `XTCE_DYN_STATUS_LOOKUP`.
#[ffi_export]
pub fn xtce_dyn_argument_slots(
    m: &xtce_dyn_mission,
    n: xtce_dyn_node,
    name: Option<char_p::Ref<'_>>,
    out: Option<&mut xtce_dyn_slots>,
    why: c_slice::Mut<'_, u8>,
    why_len: Option<&mut usize>,
) -> xtce_dyn_result {
    lookup(&m.m, out, Told::new(why, why_len), || {
        let n = node(&m.m, n).ok_or(LOOK_FOREIGN)?;
        let p = text(name).ok_or(LOOK_BAD_NAME)?;
        m.m.argument_slots(n, p).map(c_slots).map_err(Missed::Look)
    })
}

/// Looks the slot of a fixed value or an argument of a container or
/// meta-command up by its name in the node.
///
/// # Arguments
///
/// * `m`       - The mission.
/// * `n`       - The container or meta-command.
/// * `name`    - The entry's name, NUL-terminated, to a scalar.
/// * `out`     - Where the handle goes.
/// * `why`     - Where the whole message goes on failure, naming the path and
///               the places tried.
/// * `why_len` - Where the bytes the message takes go, or NULL.
///
/// # Returns
///
/// Success, or `XTCE_DYN_STATUS_LOOKUP`.
#[ffi_export]
pub fn xtce_dyn_entry(
    m: &xtce_dyn_mission,
    n: xtce_dyn_node,
    name: Option<char_p::Ref<'_>>,
    out: Option<&mut xtce_dyn_slot>,
    why: c_slice::Mut<'_, u8>,
    why_len: Option<&mut usize>,
) -> xtce_dyn_result {
    lookup(&m.m, out, Told::new(why, why_len), || {
        let n = node(&m.m, n).ok_or(LOOK_FOREIGN)?;
        let p = text(name).ok_or(LOOK_BAD_NAME)?;
        m.m.entry(n, p).map(c_slot).map_err(Missed::Look)
    })
}

/// Looks the slots of an entry's whole value up by its name in the node.
///
/// # Arguments
///
/// * `m`       - The mission.
/// * `n`       - The container or meta-command.
/// * `name`    - The entry's name, NUL-terminated.
/// * `out`     - Where the slots go.
/// * `why`     - Where the whole message goes on failure, naming the path and
///               the places tried.
/// * `why_len` - Where the bytes the message takes go, or NULL.
///
/// # Returns
///
/// Success, or `XTCE_DYN_STATUS_LOOKUP`.
#[ffi_export]
pub fn xtce_dyn_entry_slots(
    m: &xtce_dyn_mission,
    n: xtce_dyn_node,
    name: Option<char_p::Ref<'_>>,
    out: Option<&mut xtce_dyn_slots>,
    why: c_slice::Mut<'_, u8>,
    why_len: Option<&mut usize>,
) -> xtce_dyn_result {
    lookup(&m.m, out, Told::new(why, why_len), || {
        let n = node(&m.m, n).ok_or(LOOK_FOREIGN)?;
        let p = text(name).ok_or(LOOK_BAD_NAME)?;
        m.m.entry_slots(n, p).map(c_slots).map_err(Missed::Look)
    })
}

/// Gives one slot of a run.
///
/// # Arguments
///
/// * `s` - The run.
/// * `i` - The slot's place in it.
///
/// # Returns
///
/// The slot's handle, which is no slot of the mission if `i` is past the
/// run's end.
#[ffi_export]
pub fn xtce_dyn_slots_get(s: xtce_dyn_slots, i: usize) -> xtce_dyn_slot {
    xtce_dyn_slot {
        mission: s.mission,
        index: if i < s.count {
            s.first.saturating_add(i)
        } else {
            usize::MAX
        },
    }
}

/// Writes a SpaceSystem's path.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `h`   - The SpaceSystem.
/// * `buf` - Where the path goes.
///
/// # Returns
///
/// The bytes the path takes, without its NUL; 0 for a handle that isn't
/// the mission's.
#[ffi_export]
pub fn xtce_dyn_path_of_space(
    m: &xtce_dyn_mission,
    h: xtce_dyn_space,
    buf: c_slice::Mut<'_, u8>,
) -> usize {
    let p = space(&m.m, h).map(|h| m.m.path_of_space_system(h));
    put(buf, p.as_deref().unwrap_or("").as_bytes())
}

/// Writes a container's or meta-command's path.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `h`   - The node.
/// * `buf` - Where the path goes.
///
/// # Returns
///
/// The bytes the path takes, without its NUL; 0 for a handle that isn't
/// the mission's.
#[ffi_export]
pub fn xtce_dyn_path_of_node(
    m: &xtce_dyn_mission,
    h: xtce_dyn_node,
    buf: c_slice::Mut<'_, u8>,
) -> usize {
    let p = node(&m.m, h).map_or("", |h| m.m.path_of_node(h));
    put(buf, p.as_bytes())
}

/// Writes a slot's path.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `h`   - The slot.
/// * `buf` - Where the path goes.
///
/// # Returns
///
/// The bytes the path takes, without its NUL; 0 for a handle that isn't
/// the mission's.
#[ffi_export]
pub fn xtce_dyn_path_of_slot(
    m: &xtce_dyn_mission,
    h: xtce_dyn_slot,
    buf: c_slice::Mut<'_, u8>,
) -> usize {
    let p = slot(&m.m, h).map_or("", |h| m.m.path_of_slot(h));
    put(buf, p.as_bytes())
}

/// Writes the kind of a slot's type: `int`, `float`, `enum`, `bool`,
/// `string`, `binary` or `time`.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `h`   - The slot.
/// * `buf` - Where the kind goes.
///
/// # Returns
///
/// The bytes the kind takes, without its NUL; 0 for a handle that isn't
/// the mission's.
#[ffi_export]
pub fn xtce_dyn_slot_kind(
    m: &xtce_dyn_mission,
    h: xtce_dyn_slot,
    buf: c_slice::Mut<'_, u8>,
) -> usize {
    let t = slot(&m.m, h).map(|h| m.m.slot_type(h));
    put(buf, t.as_ref().map_or("", |t| t.kind()).as_bytes())
}

/// Gives a time's kind.
///
/// # Arguments
///
/// * `time` - The kind, as the Rust codec names it, if it is a time.
///
/// # Returns
///
/// 1 for an absolute time, 2 for a relative one, 0 for no time.
fn time_kind(time: Option<&str>) -> c_int {
    match time {
        Some("absolute") => 1,
        Some(_) => 2,
        None => 0,
    }
}

/// Says whether a slot holds a time.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `h` - The slot.
///
/// # Returns
///
/// 1 for an absolute time, 2 for a relative one, 0 for neither or a
/// handle that isn't the mission's.
#[ffi_export]
pub fn xtce_dyn_slot_time(m: &xtce_dyn_mission, h: xtce_dyn_slot) -> c_int {
    let t = slot(&m.m, h).map(|h| m.m.slot_type(h));
    time_kind(t.as_ref().and_then(|t| t.time()))
}

/// Gives a slot's type.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `h`   - The slot.
/// * `out` - Where the type goes.
///
/// # Returns
///
/// Success, or `XTCE_DYN_STATUS_LOOKUP` for a handle that isn't the
/// mission's.
#[ffi_export]
pub fn xtce_dyn_slot_type(
    m: &xtce_dyn_mission,
    h: xtce_dyn_slot,
    out: Option<&mut xtce_dyn_type>,
) -> xtce_dyn_result {
    lookup(&m.m, out, Told::new(c_slice::Mut::default(), None), || {
        let h = slot(&m.m, h).ok_or(LOOK_FOREIGN)?;
        Ok(c_type(&m.m.slot_type(h)))
    })
}

/// Writes a type's kind, as `xtce_dyn_slot_kind` does.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `h`   - The type.
/// * `buf` - Where the kind goes.
///
/// # Returns
///
/// The bytes the kind takes, without its NUL; 0 for a handle that isn't
/// the mission's.
#[ffi_export]
pub fn xtce_dyn_type_kind(
    m: &xtce_dyn_mission,
    h: xtce_dyn_type,
    buf: c_slice::Mut<'_, u8>,
) -> usize {
    let t = ty(&m.m, h);
    put(buf, t.as_ref().map_or("", |t| t.kind()).as_bytes())
}

/// Says whether a type is a time, as `xtce_dyn_slot_time` does.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `h` - The type.
///
/// # Returns
///
/// 1 for an absolute time, 2 for a relative one, 0 for neither or a
/// handle that isn't the mission's.
#[ffi_export]
pub fn xtce_dyn_type_time(m: &xtce_dyn_mission, h: xtce_dyn_type) -> c_int {
    time_kind(ty(&m.m, h).as_ref().and_then(|t| t.time()))
}

/// Says whether a type is calibrated.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `h` - The type.
///
/// # Returns
///
/// Whether it is; false for a handle that isn't the mission's.
#[ffi_export]
pub fn xtce_dyn_type_calibrated(
    m: &xtce_dyn_mission,
    h: xtce_dyn_type,
) -> bool {
    ty(&m.m, h).is_some_and(|t| t.calibrated())
}

/// Shows a value of a type as text, as the type's ToString's
/// NumberFormat asks, with a NUL after it. It allocates nothing.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `h`     - The type.
/// * `value` - The value: an integer (`XTCE_DYN_KIND_INT` or
///             `XTCE_DYN_KIND_BIG`) or a float (`XTCE_DYN_KIND_FLOAT`).
/// * `buf`   - Where the text goes; an empty string where it fails, if
///             there is room.
/// * `len`   - Filled in with the text's length, without its NUL, or
///             NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_ERROR_NULL` for a NULL value;
/// `XTCE_DYN_ERROR_FOREIGN` for a handle that isn't the mission's;
/// `XTCE_DYN_ERROR_NO_FORMAT` for a type without a ToString or a value
/// that isn't an integer or a float; `XTCE_DYN_ERROR_FORMAT` where the
/// NumberFormat can't show the value or `buf` is too small.
#[ffi_export]
pub fn xtce_dyn_type_format<'v>(
    m: &xtce_dyn_mission,
    h: xtce_dyn_type,
    value: Option<&'v xtce_dyn_datum<'v>>,
    buf: c_slice::Mut<'_, u8>,
    len: Option<&mut usize>,
) -> xtce_dyn_result {
    guard(|| {
        let out = buf.as_slice();
        if let Some(first) = out.first_mut() {
            *first = 0;
        }
        let Some(value) = value else {
            return fail(XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_ERROR_NULL);
        };
        let Some(t) = ty(&m.m, h) else {
            return fail(XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_ERROR_FOREIGN);
        };
        let no_format =
            fail(XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_ERROR_NO_FORMAT);
        let Ok(d) = rust_datum(value) else {
            return no_format;
        };
        // Room for the NUL after the text.
        let room = out.len().saturating_sub(1);
        let failed = |e: PacketError| {
            let reason = match &e {
                PacketError::Unformattable { reason, .. } => {
                    tcsxtce::numfmt::REASONS
                        .iter()
                        .position(|(t, _)| t == reason)
                        .unwrap_or(usize::MAX)
                }
                _ => usize::MAX,
            };
            xtce_dyn_result {
                packet: packet_code(&e),
                n: reason,
                mission: number(&m.m),
                ..fail(XTCE_DYN_STATUS_PACKET, XTCE_DYN_ERROR_FORMAT)
            }
        };
        match t.format(d, &mut out[..room]) {
            Ok(n) => {
                let Some(nul) = out.get_mut(n) else {
                    return failed(PacketError::NoSpace {
                        field: FormatError::FIELD,
                    });
                };
                *nul = 0;
                if let Some(len) = len {
                    *len = n;
                }
                OK
            }
            Err(FormatError::Packet(e)) => {
                if let Some(first) = out.first_mut() {
                    *first = 0;
                }
                failed(e)
            }
            Err(_) => no_format,
        }
    })
}

/// Gives the range of the values of an integer type, from its
/// ValidRange or its encoding.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `h`   - The type.
/// * `min` - Where the least goes, or NULL.
/// * `max` - Where the greatest goes, or NULL.
///
/// # Returns
///
/// Whether the type has one.
#[ffi_export]
pub fn xtce_dyn_type_valid_range(
    m: &xtce_dyn_mission,
    h: xtce_dyn_type,
    min: Option<&mut i64>,
    max: Option<&mut i64>,
) -> bool {
    let Some((lo, hi)) = ty(&m.m, h).and_then(|t| t.valid_range()) else {
        return false;
    };
    if let Some(min) = min {
        *min = lo;
    }
    if let Some(max) = max {
        *max = hi;
    }
    true
}

/// Gives how many labels an enumerated type has.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `h` - The type.
///
/// # Returns
///
/// The count; 0 for another type or a handle that isn't the mission's.
#[ffi_export]
pub fn xtce_dyn_type_label_count(
    m: &xtce_dyn_mission,
    h: xtce_dyn_type,
) -> usize {
    ty(&m.m, h).map_or(0, |t| t.model().labels.len())
}

/// Writes one label of an enumerated type, and gives its value.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `h`     - The type.
/// * `i`     - The label's place.
/// * `buf`   - Where the label goes.
/// * `value` - Where its value goes, or NULL.
///
/// # Returns
///
/// The bytes the label takes, without its NUL; 0 if there is no such
/// label.
#[ffi_export]
pub fn xtce_dyn_type_label(
    m: &xtce_dyn_mission,
    h: xtce_dyn_type,
    i: usize,
    buf: c_slice::Mut<'_, u8>,
    value: Option<&mut i64>,
) -> usize {
    let t = ty(&m.m, h);
    // Read in place, rather than collected, so that nothing allocates.
    let label = t.as_ref().and_then(|t| {
        let l = t.model().labels.get(i)?;
        Some((l.label.as_str(), l.value))
    });
    let Some((label, v)) = label else {
        return put(buf, b"");
    };
    if let Some(value) = value {
        *value = v;
    }
    put(buf, label.as_bytes())
}

/// Says whether a container is abstract: one that no packet is, but that
/// others extend.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `h` - The container or meta-command.
///
/// # Returns
///
/// Whether it is; false for a handle that isn't the mission's.
#[ffi_export]
pub fn xtce_dyn_is_abstract(m: &xtce_dyn_mission, h: xtce_dyn_node) -> bool {
    node(&m.m, h).is_some_and(|h| m.m.is_abstract(h))
}

/// Gives the most bytes a packet of a node takes.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `h` - The container or meta-command.
///
/// # Returns
///
/// The bytes, or 0 if there is no bound or the handle isn't the
/// mission's.
#[ffi_export]
pub fn xtce_dyn_max_bytes(m: &xtce_dyn_mission, h: xtce_dyn_node) -> usize {
    node(&m.m, h).and_then(|h| m.m.max_bytes(h)).unwrap_or(0)
}

/// Gives how many slots hold values of no bounded size.
///
/// # Arguments
///
/// * `m` - The mission.
///
/// # Returns
///
/// The count.
#[ffi_export]
pub fn xtce_dyn_unbounded_count(m: &xtce_dyn_mission) -> usize {
    m.m.unbounded().len()
}

/// Gives one of the slots that hold values of no bounded size.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `i` - Its place in the list.
///
/// # Returns
///
/// The slot, which is no slot of the mission if `i` is past the end.
#[ffi_export]
pub fn xtce_dyn_unbounded(m: &xtce_dyn_mission, i: usize) -> xtce_dyn_slot {
    match m.m.unbounded().get(i) {
        Some(&s) => c_slot(s),
        None => xtce_dyn_slot {
            mission: 0,
            index: usize::MAX,
        },
    }
}

/// Writes what the mission uses that the codec doesn't run yet, a line
/// for each.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `buf` - Where the lines go.
///
/// # Returns
///
/// The bytes the lines take, without their NUL.
#[ffi_export]
pub fn xtce_dyn_unsupported(
    m: &xtce_dyn_mission,
    buf: c_slice::Mut<'_, u8>,
) -> usize {
    let lines: String =
        m.m.unsupported().into_iter().map(|l| l + "\n").collect();
    put(buf, lines.as_bytes())
}

// --- algorithms --------------------------------------------------------

/// Gives how many algorithms the mission's packets need functions for.
///
/// # Arguments
///
/// * `m` - The mission.
///
/// # Returns
///
/// The count.
#[ffi_export]
pub fn xtce_dyn_algorithm_count(m: &xtce_dyn_mission) -> usize {
    m.m.algorithms().len()
}

/// Writes the name and the kind of function of one algorithm the
/// mission's packets need a function for.
///
/// # Arguments
///
/// * `m`        - The mission.
/// * `i`        - Its place in the list.
/// * `name`     - Where its name goes.
/// * `name_len` - Where the bytes its name takes go, without its NUL, or NULL.
/// * `kind`     - Where its kind goes: `criterion`, `outputs`, `alarm`,
///                `checksum`, `binary_from`, `binary_to`, `time_from`,
///                `time_to`, `stream_decode` or `bit_invert`.
/// * `kind_len` - Where the bytes its kind takes go, or NULL.
/// * `set`      - Where whether its function is set goes, or NULL.
///
/// # Returns
///
/// Success, or `XTCE_DYN_STATUS_ARGUMENT` past the end of the list.
#[ffi_export]
pub fn xtce_dyn_algorithm(
    m: &xtce_dyn_mission,
    i: usize,
    name: c_slice::Mut<'_, u8>,
    name_len: Option<&mut usize>,
    kind: c_slice::Mut<'_, u8>,
    kind_len: Option<&mut usize>,
    set: Option<&mut bool>,
) -> xtce_dyn_result {
    let all = m.m.algorithms();
    let Some(&(n, k, is_set)) = all.get(i) else {
        return fail(XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_ERROR_NO_ALGORITHM);
    };
    tell_bytes(Told::new(name, name_len), n.as_bytes());
    tell_bytes(Told::new(kind, kind_len), k.as_bytes());
    if let Some(set) = set {
        *set = is_set;
    }
    OK
}

/// An application's context for its functions, kept as its address, and
/// what frees it once no function needs it.
struct Context {
    /// The context's address.
    ctx: usize,
    /// What frees it, if anything.
    free: Option<xtce_dyn_free_fn>,
}

impl Context {
    /// Gives the context as C's pointer.
    ///
    /// # Returns
    ///
    /// The pointer.
    fn ptr(&self) -> *mut c_void {
        self.ctx as *mut c_void
    }

    /// Calls an application's C function of a custom algorithm, given
    /// the context and the algorithm's inputs, held here so that they
    /// live through the call.
    ///
    /// # Arguments
    ///
    /// * `x`    - The inputs.
    /// * `call` - Calls the function, given the context's pointer and
    ///            the inputs' pointer.
    ///
    /// # Returns
    ///
    /// What the call gives.
    fn call_in<R>(
        &self,
        x: &Inputs<'_>,
        call: impl FnOnce(*mut c_void, *const xtce_dyn_inputs<'static>) -> R,
    ) -> R {
        let held = xtce_dyn_inputs { i: *x };
        call(self.ptr(), inputs_ptr(&held))
    }
}

impl Drop for Context {
    fn drop(&mut self) {
        if let Some(f) = self.free {
            f(self.ptr());
        }
    }
}

/// Keeps an application's context, to share with the function that uses
/// it.
///
/// # Arguments
///
/// * `ctx`  - The context.
/// * `free` - What frees it, or `None`.
///
/// # Returns
///
/// The context, which frees itself when the last function holding it is
/// dropped.
fn context(ctx: *mut c_void, free: Option<xtce_dyn_free_fn>) -> Arc<Context> {
    Arc::new(Context {
        ctx: ctx as usize,
        free,
    })
}

/// Sets the function of an algorithm.
///
/// # Arguments
///
/// * `m`    - The mission, used by nothing else.
/// * `name` - The algorithm's name, NUL-terminated.
/// * `f`    - The function.
/// * `why`  - Where the whole message goes on failure, naming the
///            algorithm; an empty one on success.
///
/// # Returns
///
/// Success, `XTCE_DYN_STATUS_LOOKUP` if the mission has no such
/// algorithm, or `XTCE_DYN_STATUS_ARGUMENT` if one of its streams is still
/// alive.
fn set(
    m: &mut xtce_dyn_mission,
    name: Option<char_p::Ref<'_>>,
    f: Algorithm,
    why: Told<'_>,
) -> xtce_dyn_result {
    guard(move || {
        let r = (|| -> Result<(), Missed> {
            let name = text(name).ok_or(fail(
                XTCE_DYN_STATUS_ARGUMENT,
                XTCE_DYN_ERROR_BAD_NAME,
            ))?;
            let mm = Arc::get_mut(&mut m.m).ok_or(fail(
                XTCE_DYN_STATUS_ARGUMENT,
                XTCE_DYN_ERROR_STREAMS_ALIVE,
            ))?;
            mm.set_algorithm(name, f).map_err(Missed::Look)
        })();
        match r {
            Ok(()) => {
                tell_bytes(why, b"");
                OK
            }
            Err(e) => missed(&m.m, e, why),
        }
    })
}

/// Frees an application's context.
pub type xtce_dyn_free_fn = extern "C" fn(ctx: *mut c_void);

/// The inputs of a custom algorithm, as its function is given them: valid
/// only during the call, and read with the `xtce_dyn_inputs_` and
/// `xtce_dyn_input_` functions.
#[derive_ReprC]
#[repr(opaque)]
pub struct xtce_dyn_inputs<'a> {
    /// The inputs.
    i: Inputs<'a>,
}

/// Gives a custom algorithm's inputs to its C function, which can't name
/// how long they live: the function type says `'static`, and the
/// functions that read them, called during the call, borrow them for no
/// longer than it.
///
/// # Arguments
///
/// * `x` - The inputs.
///
/// # Returns
///
/// The pointer.
fn inputs_ptr(x: &xtce_dyn_inputs<'_>) -> *const xtce_dyn_inputs<'static> {
    std::ptr::from_ref(x).cast::<xtce_dyn_inputs<'static>>()
}

/// The most steps an `xtce_dyn_input` takes into an input.
pub const XTCE_DYN_INPUT_DEPTH: usize = 16;

/// Where a value is among a custom algorithm's inputs: an input, or an
/// element or member inside it. It holds no pointer, so it can be kept
/// and used for each call's inputs.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct xtce_dyn_input {
    /// The input's place, from 0, in its InputSet's order.
    pub index: usize,
    /// How many of `steps` are taken.
    pub depth: usize,
    /// Each step: the place, from 0, of an array's element (in encoding
    /// order) or an aggregate's member (in its type's order).
    pub steps: [usize; XTCE_DYN_INPUT_DEPTH],
}

/// A custom algorithm's criterion: puts into `*out` whether its inputs
/// meet it and returns true, or returns false if it can't say, which is
/// an error, `XTCE_PK_CRITERION_FAILED`, naming the algorithm.
pub type xtce_dyn_criterion_fn = extern "C" fn(
    ctx: *mut c_void,
    inputs: *const xtce_dyn_inputs<'static>,
    out: *mut bool,
) -> bool;

/// A CustomAlgorithm of several outputs: fills `outputs`, `m` of them,
/// from the inputs, and says whether it could.
pub type xtce_dyn_outputs_fn = extern "C" fn(
    ctx: *mut c_void,
    inputs: *const xtce_dyn_inputs<'static>,
    outputs: *mut f64,
    m: usize,
) -> bool;

/// A CustomAlarm's algorithm: puts into `*out` the level of its inputs,
/// 0 (normal) to 5 (severe), and returns true, or returns false if it
/// can't give one. False is an error, `XTCE_PK_ALARM_FAILED`, and a level
/// above 5 one too, `XTCE_PK_ALARM_LEVEL`, each naming the value and the
/// algorithm.
pub type xtce_dyn_alarm_fn = extern "C" fn(
    ctx: *mut c_void,
    inputs: *const xtce_dyn_inputs<'static>,
    out: *mut u8,
) -> bool;

/// A custom checksum: puts into `*out` the checksum of the bits `start`
/// to `end` of a packet of `len` bytes and returns true, or returns false
/// if it can't compute it, which fails the packet with
/// `XTCE_PK_CHECKSUM_FAILED`, naming the field and the algorithm.
pub type xtce_dyn_checksum_fn = extern "C" fn(
    ctx: *mut c_void,
    data: *const u8,
    len: usize,
    start: usize,
    end: usize,
    out: *mut u64,
) -> bool;

/// Decodes binary data: from the bytes `data`, `n` of them, into `out`,
/// of `cap` bytes, setting the bytes it took and the bytes it made (or
/// needs, if more than `cap`); false if they don't decode.
pub type xtce_dyn_binary_from_fn = extern "C" fn(
    ctx: *mut c_void,
    data: *const u8,
    n: usize,
    out: *mut u8,
    cap: usize,
    took: *mut usize,
    made: *mut usize,
) -> bool;

/// Encodes binary data: from the bytes `data`, `n` of them, into `out`,
/// of `cap` bytes, setting the bytes it made (or needs, if more than
/// `cap`); false if they don't encode.
pub type xtce_dyn_binary_to_fn = extern "C" fn(
    ctx: *mut c_void,
    data: *const u8,
    n: usize,
    out: *mut u8,
    cap: usize,
    made: *mut usize,
) -> bool;

/// Decodes a time: from the bytes `data`, `n` of them, setting the bytes
/// it took and the seconds; false if they don't decode.
pub type xtce_dyn_time_from_fn = extern "C" fn(
    ctx: *mut c_void,
    data: *const u8,
    n: usize,
    took: *mut usize,
    seconds: *mut f64,
) -> bool;

/// Encodes a time: the seconds into `out`, of `cap` bytes, setting the
/// bytes it made (or needs, if more than `cap`); false if they don't
/// encode.
pub type xtce_dyn_time_to_fn = extern "C" fn(
    ctx: *mut c_void,
    seconds: f64,
    out: *mut u8,
    cap: usize,
    made: *mut usize,
) -> bool;

/// A CustomStream's DecodingAlgorithm: decodes the bytes `data`, `n` of
/// them, giving what they decode to `xtce_dyn_emit`, in pieces, and
/// returns true, or returns false if it can't decode them, which stops
/// the stream with an error, `XTCE_DYN_ERROR_DECODE`, naming the stream
/// and the algorithm.
pub type xtce_dyn_stream_decode_fn =
    extern "C" fn(ctx: *mut c_void, data: *const u8, n: usize) -> bool;

/// An InvertAlgorithm: puts into `*out` the bit a decoded bit stands for
/// under `--resolve-open invert-target:decoded-bits`, or the level a level
/// of the line stands for under `levels`, 0 or 1, and returns true, or
/// returns false if it can't say. False, or an answer that is neither 0
/// nor 1, stops the stream with an error.
pub type xtce_dyn_bit_invert_fn =
    extern "C" fn(ctx: *mut c_void, bit: u8, out: *mut u8) -> bool;

/// A custom checksum, as `xtce_dyn_checksum_fn`, whose algorithm has inputs,
/// given them after `ctx`.
pub type xtce_dyn_checksum_in_fn = extern "C" fn(
    ctx: *mut c_void,
    inputs: *const xtce_dyn_inputs<'static>,
    data: *const u8,
    len: usize,
    start: usize,
    end: usize,
    out: *mut u64,
) -> bool;

/// A FromBinaryTransformAlgorithm of binary data, as
/// `xtce_dyn_binary_from_fn`, whose algorithm has inputs, given them after
/// `ctx`.
pub type xtce_dyn_binary_from_in_fn = extern "C" fn(
    ctx: *mut c_void,
    inputs: *const xtce_dyn_inputs<'static>,
    data: *const u8,
    n: usize,
    out: *mut u8,
    cap: usize,
    took: *mut usize,
    made: *mut usize,
) -> bool;

/// A ToBinaryTransformAlgorithm of binary data, as
/// `xtce_dyn_binary_to_fn`, whose algorithm has inputs, given them after
/// `ctx`.
pub type xtce_dyn_binary_to_in_fn = extern "C" fn(
    ctx: *mut c_void,
    inputs: *const xtce_dyn_inputs<'static>,
    data: *const u8,
    n: usize,
    out: *mut u8,
    cap: usize,
    made: *mut usize,
) -> bool;

/// A decoding of a time of a custom encoding, as `xtce_dyn_time_from_fn`,
/// whose algorithm has inputs, given them after `ctx`.
pub type xtce_dyn_time_from_in_fn = extern "C" fn(
    ctx: *mut c_void,
    inputs: *const xtce_dyn_inputs<'static>,
    data: *const u8,
    n: usize,
    took: *mut usize,
    seconds: *mut f64,
) -> bool;

/// An encoding of a time of a custom encoding, as `xtce_dyn_time_to_fn`,
/// whose algorithm has inputs, given them after `ctx`.
pub type xtce_dyn_time_to_in_fn = extern "C" fn(
    ctx: *mut c_void,
    inputs: *const xtce_dyn_inputs<'static>,
    seconds: f64,
    out: *mut u8,
    cap: usize,
    made: *mut usize,
) -> bool;

/// A CustomStream's DecodingAlgorithm, which gives what it decodes to
/// `xtce_dyn_emit`, as `xtce_dyn_stream_decode_fn`, whose algorithm has
/// inputs, given them after `ctx`.
pub type xtce_dyn_stream_decode_in_fn = extern "C" fn(
    ctx: *mut c_void,
    inputs: *const xtce_dyn_inputs<'static>,
    data: *const u8,
    n: usize,
) -> bool;

/// An InvertAlgorithm: the bit a bit or the level a level stands for, as
/// `xtce_dyn_bit_invert_fn`, whose algorithm has inputs, given them after
/// `ctx`.
pub type xtce_dyn_bit_invert_in_fn = extern "C" fn(
    ctx: *mut c_void,
    inputs: *const xtce_dyn_inputs<'static>,
    bit: u8,
    out: *mut u8,
) -> bool;

/// Sets the function of a custom algorithm's criterion.
///
/// # Arguments
///
/// * `m`       - The mission, used by no other thread and no stream.
/// * `name`    - The algorithm's name, NUL-terminated.
/// * `f`       - The function.
/// * `ctx`     - What `f` is given first.
/// * `free`    - What frees `ctx` once the mission no longer needs it,
///               or NULL.
/// * `why`     - Where the whole message goes on failure, naming the
///               algorithm.
/// * `why_len` - Where the bytes the message takes go, or NULL.
///
/// # Returns
///
/// Success, `XTCE_DYN_STATUS_LOOKUP` if the mission has no such
/// algorithm, or `XTCE_DYN_STATUS_ARGUMENT`.
#[ffi_export]
pub fn xtce_dyn_set_criterion(
    m: &mut xtce_dyn_mission,
    name: Option<char_p::Ref<'_>>,
    f: xtce_dyn_criterion_fn,
    ctx: *mut c_void,
    free: Option<xtce_dyn_free_fn>,
    why: c_slice::Mut<'_, u8>,
    why_len: Option<&mut usize>,
) -> xtce_dyn_result {
    let c = context(ctx, free);
    let a = Algorithm::criterion(move |x| {
        c.call_in(x, |c, i| {
            let mut out = false;
            f(c, i, &mut out).then_some(out)
        })
    });
    set(m, name, a, Told::new(why, why_len))
}

/// Sets the function of a CustomAlgorithm of several outputs.
///
/// # Arguments
///
/// * `m`       - The mission, used by no other thread and no stream.
/// * `name`    - The algorithm's name, NUL-terminated.
/// * `f`       - The function.
/// * `ctx`     - What `f` is given first.
/// * `free`    - What frees `ctx` once the mission no longer needs it,
///               or NULL.
/// * `why`     - Where the whole message goes on failure, naming the
///               algorithm.
/// * `why_len` - Where the bytes the message takes go, or NULL.
///
/// # Returns
///
/// Success, `XTCE_DYN_STATUS_LOOKUP` if the mission has no such
/// algorithm, or `XTCE_DYN_STATUS_ARGUMENT`.
#[ffi_export]
pub fn xtce_dyn_set_outputs(
    m: &mut xtce_dyn_mission,
    name: Option<char_p::Ref<'_>>,
    f: xtce_dyn_outputs_fn,
    ctx: *mut c_void,
    free: Option<xtce_dyn_free_fn>,
    why: c_slice::Mut<'_, u8>,
    why_len: Option<&mut usize>,
) -> xtce_dyn_result {
    let c = context(ctx, free);
    let a = Algorithm::outputs(move |x, o| {
        c.call_in(x, |c, i| f(c, i, o.as_mut_ptr(), o.len()))
    });
    set(m, name, a, Told::new(why, why_len))
}

/// Sets the function of an alarm's algorithm.
///
/// # Arguments
///
/// * `m`       - The mission, used by no other thread and no stream.
/// * `name`    - The algorithm's name, NUL-terminated.
/// * `f`       - The function.
/// * `ctx`     - What `f` is given first.
/// * `free`    - What frees `ctx` once the mission no longer needs it,
///               or NULL.
/// * `why`     - Where the whole message goes on failure, naming the
///               algorithm.
/// * `why_len` - Where the bytes the message takes go, or NULL.
///
/// # Returns
///
/// Success, `XTCE_DYN_STATUS_LOOKUP` if the mission has no such
/// algorithm, or `XTCE_DYN_STATUS_ARGUMENT`.
#[ffi_export]
pub fn xtce_dyn_set_alarm(
    m: &mut xtce_dyn_mission,
    name: Option<char_p::Ref<'_>>,
    f: xtce_dyn_alarm_fn,
    ctx: *mut c_void,
    free: Option<xtce_dyn_free_fn>,
    why: c_slice::Mut<'_, u8>,
    why_len: Option<&mut usize>,
) -> xtce_dyn_result {
    let c = context(ctx, free);
    let a = Algorithm::alarm(move |x| {
        c.call_in(x, |c, i| {
            let mut out = 0u8;
            f(c, i, &mut out).then_some(out)
        })
    });
    set(m, name, a, Told::new(why, why_len))
}

/// Gives how many inputs a custom algorithm has.
///
/// # Arguments
///
/// * `inputs` - The inputs its function was given.
///
/// # Returns
///
/// The number, absent ones included.
#[ffi_export]
pub fn xtce_dyn_inputs_len<'a>(inputs: &'a xtce_dyn_inputs<'a>) -> usize {
    inputs.i.len()
}

/// Gives the name of one of a custom algorithm's inputs: its inputName,
/// else the name of the parameter, argument or constant it is.
///
/// # Arguments
///
/// * `inputs` - The inputs its function was given.
/// * `index`  - The input's place, from 0.
/// * `out`    - Where the name goes, as UTF-8 that is not NUL-terminated,
///              valid while the mission lives; empty if there is none.
/// * `has`    - Where whether there is such an input goes, or NULL.
///
/// # Returns
///
/// Success.
#[ffi_export]
pub fn xtce_dyn_inputs_name<'a>(
    inputs: &'a xtce_dyn_inputs<'a>,
    index: usize,
    out: Out<'a, c_slice::Ref<'a, u8>>,
    has: Option<&mut bool>,
) -> xtce_dyn_result {
    let name = inputs.i.name(index);
    out.write(c_slice::Ref::from(name.unwrap_or("").as_bytes()));
    if let Some(has) = has {
        *has = name.is_some();
    }
    OK
}

/// Finds one of a custom algorithm's inputs by its name.
///
/// # Arguments
///
/// * `inputs` - The inputs its function was given.
/// * `name`   - The name, as `xtce_dyn_inputs_name` gives it,
///              NUL-terminated.
/// * `out`    - Where the input's place goes; 0 if there is none.
/// * `has`    - Where whether there is such an input goes, or NULL.
///
/// # Returns
///
/// Success, or `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_BAD_NAME`
/// for a NULL or non-UTF-8 name.
#[ffi_export]
pub fn xtce_dyn_inputs_index<'a>(
    inputs: &'a xtce_dyn_inputs<'a>,
    name: Option<char_p::Ref<'_>>,
    out: &mut usize,
    has: Option<&mut bool>,
) -> xtce_dyn_result {
    *out = 0;
    let Some(name) = text(name) else {
        return fail(XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_ERROR_BAD_NAME);
    };
    let i = inputs.i.index(name);
    *out = i.unwrap_or(0);
    if let Some(has) = has {
        *has = i.is_some();
    }
    OK
}

/// Makes the place of one of a custom algorithm's inputs, as a whole.
///
/// # Arguments
///
/// * `index` - The input's place, from 0.
///
/// # Returns
///
/// The place, with no steps into it.
#[ffi_export]
pub fn xtce_dyn_input_at(index: usize) -> xtce_dyn_input {
    xtce_dyn_input {
        index,
        depth: 0,
        steps: [0; XTCE_DYN_INPUT_DEPTH],
    }
}

/// Makes the place of an element or member inside a value among a
/// custom algorithm's inputs.
///
/// # Arguments
///
/// * `at`  - The value's place.
/// * `k`   - The place, from 0, of an array's element (in encoding
///           order) or an aggregate's member (in its type's order).
/// * `out` - Where the new place goes; `at` itself on failure.
///
/// # Returns
///
/// Success, or `XTCE_DYN_STATUS_ARGUMENT` with
/// `XTCE_DYN_ERROR_INPUT_DEPTH` if `at` already takes
/// `XTCE_DYN_INPUT_DEPTH` steps.
#[ffi_export]
pub fn xtce_dyn_input_child(
    at: &xtce_dyn_input,
    k: usize,
    out: &mut xtce_dyn_input,
) -> xtce_dyn_result {
    *out = *at;
    let Some(step) = out.steps.get_mut(at.depth) else {
        return fail(XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_ERROR_INPUT_DEPTH);
    };
    *step = k;
    out.depth += 1;
    OK
}

/// Finds a value among a custom algorithm's inputs.
///
/// # Arguments
///
/// * `inputs` - The inputs.
/// * `at`     - The value's place.
///
/// # Returns
///
/// The value, or `None` if it is absent or there is no such value.
///
/// # Errors
///
/// `XTCE_DYN_ERROR_INPUT_DEPTH` if `at` takes more steps than it has
/// room for.
fn input_view<'a>(
    inputs: &'a xtce_dyn_inputs<'a>,
    at: &xtce_dyn_input,
) -> Result<Option<InputView<'a>>, xtce_dyn_result> {
    let Some(steps) = at.steps.get(..at.depth) else {
        return Err(fail(XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_ERROR_INPUT_DEPTH));
    };
    let mut v = inputs.i.view(at.index);
    for k in steps {
        v = v.and_then(|v| v.child(*k));
    }
    Ok(v)
}

/// Gives how many elements an array, or members an aggregate, among a
/// custom algorithm's inputs has.
///
/// # Arguments
///
/// * `inputs` - The inputs its function was given.
/// * `at`     - The array's or aggregate's place.
/// * `out`    - Where the number goes; 0 for a single value or one that
///              is absent.
/// * `has`    - Where whether the value is there goes, or NULL.
///
/// # Returns
///
/// Success, or `XTCE_DYN_STATUS_ARGUMENT` with
/// `XTCE_DYN_ERROR_INPUT_DEPTH` for a place with too many steps.
#[ffi_export]
pub fn xtce_dyn_input_len<'a>(
    inputs: &'a xtce_dyn_inputs<'a>,
    at: &xtce_dyn_input,
    out: &mut usize,
    has: Option<&mut bool>,
) -> xtce_dyn_result {
    *out = 0;
    let v = match input_view(inputs, at) {
        Ok(v) => v,
        Err(e) => return e,
    };
    *out = v.map_or(0, |v| v.len());
    if let Some(has) = has {
        *has = v.is_some();
    }
    OK
}

/// Gives the name of a member of an aggregate among a custom
/// algorithm's inputs.
///
/// # Arguments
///
/// * `inputs` - The inputs its function was given.
/// * `at`     - The aggregate's place.
/// * `k`      - The member's place, from 0, in its type's order.
/// * `out`    - Where the name goes, as UTF-8 that is not NUL-terminated,
///              valid while the mission lives; empty if there is none.
/// * `has`    - Where whether there is such a member goes, or NULL.
///
/// # Returns
///
/// Success, or `XTCE_DYN_STATUS_ARGUMENT` with
/// `XTCE_DYN_ERROR_INPUT_DEPTH` for a place with too many steps.
#[ffi_export]
pub fn xtce_dyn_input_member_name<'a>(
    inputs: &'a xtce_dyn_inputs<'a>,
    at: &xtce_dyn_input,
    k: usize,
    out: Out<'a, c_slice::Ref<'a, u8>>,
    has: Option<&mut bool>,
) -> xtce_dyn_result {
    let (name, r) = match input_view(inputs, at) {
        Ok(v) => (v.and_then(|v| v.member_name(k)), OK),
        Err(e) => (None, e),
    };
    out.write(c_slice::Ref::from(name.unwrap_or("").as_bytes()));
    if let Some(has) = has {
        *has = name.is_some();
    }
    r
}

/// Gives a single value among a custom algorithm's inputs: a number,
/// boolean, enumeration value, time, string or binary value; a Constant
/// as a string.
///
/// # Arguments
///
/// * `inputs` - The inputs its function was given.
/// * `at`     - The value's place.
/// * `wide`   - Where a wide integer's bytes go, little-endian; touched
///              only for such an integer.
/// * `out`    - Where the value goes; its bytes are the inputs' or
///              `wide`'s, valid during the call the inputs were given to.
/// * `has`    - Where whether the value is there goes, or NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with `XTCE_DYN_ERROR_NO_SCALAR`
/// for an array or aggregate, whose elements and members
/// `xtce_dyn_input_child` reaches, or with `XTCE_DYN_ERROR_INPUT_DEPTH`
/// for a place with too many steps; or `XTCE_DYN_STATUS_ARGUMENT` with
/// `XTCE_DYN_ERROR_NO_ROOM_WIDE` if a wide integer doesn't fit in
/// `wide`.
#[ffi_export]
pub fn xtce_dyn_input_get<'a>(
    inputs: &'a xtce_dyn_inputs<'a>,
    at: &xtce_dyn_input,
    wide: c_slice::Mut<'a, u8>,
    out: Out<'a, xtce_dyn_datum<'a>>,
    has: Option<&mut bool>,
) -> xtce_dyn_result {
    let (found, r) = match input_view(inputs, at) {
        Err(e) => (None, e),
        Ok(None) => (None, OK),
        Ok(Some(v)) => match v.datum() {
            None => (
                None,
                fail(XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_ERROR_NO_SCALAR),
            ),
            Some(d) => match c_datum(d, wide.as_slice()) {
                Some(c) => (Some(c), OK),
                None => (
                    None,
                    fail(XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_ERROR_NO_ROOM_WIDE),
                ),
            },
        },
    };
    if let Some(has) = has {
        *has = found.is_some();
    }
    out.write(found.unwrap_or_else(|| datum(XTCE_DYN_KIND_INT)));
    r
}

/// Sets the function of a custom checksum.
///
/// # Arguments
///
/// * `m`       - The mission, used by no other thread and no stream.
/// * `name`    - The algorithm's name, NUL-terminated.
/// * `f`       - The function.
/// * `ctx`     - What `f` is given first.
/// * `free`    - What frees `ctx` once the mission no longer needs it,
///               or NULL.
/// * `why`     - Where the whole message goes on failure, naming the
///               algorithm.
/// * `why_len` - Where the bytes the message takes go, or NULL.
///
/// # Returns
///
/// Success, `XTCE_DYN_STATUS_LOOKUP` if the mission has no such
/// algorithm, or `XTCE_DYN_STATUS_ARGUMENT`.
#[ffi_export]
pub fn xtce_dyn_set_checksum(
    m: &mut xtce_dyn_mission,
    name: Option<char_p::Ref<'_>>,
    f: xtce_dyn_checksum_fn,
    ctx: *mut c_void,
    free: Option<xtce_dyn_free_fn>,
    why: c_slice::Mut<'_, u8>,
    why_len: Option<&mut usize>,
) -> xtce_dyn_result {
    let c = context(ctx, free);
    let a = Algorithm::checksum(move |d, s, e| {
        let mut out = 0u64;
        f(c.ptr(), d.as_ptr(), d.len(), s, e, &mut out).then_some(out)
    });
    set(m, name, a, Told::new(why, why_len))
}

/// Sets the function of a binary data's FromBinaryTransformAlgorithm.
///
/// # Arguments
///
/// * `m`       - The mission, used by no other thread and no stream.
/// * `name`    - The algorithm's name, NUL-terminated.
/// * `f`       - The function.
/// * `ctx`     - What `f` is given first.
/// * `free`    - What frees `ctx` once the mission no longer needs it,
///               or NULL.
/// * `why`     - Where the whole message goes on failure, naming the
///               algorithm.
/// * `why_len` - Where the bytes the message takes go, or NULL.
///
/// # Returns
///
/// Success, `XTCE_DYN_STATUS_LOOKUP` if the mission has no such
/// algorithm, or `XTCE_DYN_STATUS_ARGUMENT`.
#[ffi_export]
pub fn xtce_dyn_set_binary_from(
    m: &mut xtce_dyn_mission,
    name: Option<char_p::Ref<'_>>,
    f: xtce_dyn_binary_from_fn,
    ctx: *mut c_void,
    free: Option<xtce_dyn_free_fn>,
    why: c_slice::Mut<'_, u8>,
    why_len: Option<&mut usize>,
) -> xtce_dyn_result {
    let c = context(ctx, free);
    let a = Algorithm::binary_from(move |b, o| {
        let (mut took, mut made) = (0, 0);
        let (op, ol) = (o.as_mut_ptr(), o.len());
        f(c.ptr(), b.as_ptr(), b.len(), op, ol, &mut took, &mut made)
            .then_some((took, made))
    });
    set(m, name, a, Told::new(why, why_len))
}

/// Sets the function of a binary data's ToBinaryTransformAlgorithm.
///
/// # Arguments
///
/// * `m`       - The mission, used by no other thread and no stream.
/// * `name`    - The algorithm's name, NUL-terminated.
/// * `f`       - The function.
/// * `ctx`     - What `f` is given first.
/// * `free`    - What frees `ctx` once the mission no longer needs it,
///               or NULL.
/// * `why`     - Where the whole message goes on failure, naming the
///               algorithm.
/// * `why_len` - Where the bytes the message takes go, or NULL.
///
/// # Returns
///
/// Success, `XTCE_DYN_STATUS_LOOKUP` if the mission has no such
/// algorithm, or `XTCE_DYN_STATUS_ARGUMENT`.
#[ffi_export]
pub fn xtce_dyn_set_binary_to(
    m: &mut xtce_dyn_mission,
    name: Option<char_p::Ref<'_>>,
    f: xtce_dyn_binary_to_fn,
    ctx: *mut c_void,
    free: Option<xtce_dyn_free_fn>,
    why: c_slice::Mut<'_, u8>,
    why_len: Option<&mut usize>,
) -> xtce_dyn_result {
    let c = context(ctx, free);
    let a = Algorithm::binary_to(move |b, o| {
        let mut made = 0;
        f(
            c.ptr(),
            b.as_ptr(),
            b.len(),
            o.as_mut_ptr(),
            o.len(),
            &mut made,
        )
        .then_some(made)
    });
    set(m, name, a, Told::new(why, why_len))
}

/// Sets the function that decodes a time of a custom encoding.
///
/// # Arguments
///
/// * `m`       - The mission, used by no other thread and no stream.
/// * `name`    - The algorithm's name, NUL-terminated.
/// * `f`       - The function.
/// * `ctx`     - What `f` is given first.
/// * `free`    - What frees `ctx` once the mission no longer needs it,
///               or NULL.
/// * `why`     - Where the whole message goes on failure, naming the
///               algorithm.
/// * `why_len` - Where the bytes the message takes go, or NULL.
///
/// # Returns
///
/// Success, `XTCE_DYN_STATUS_LOOKUP` if the mission has no such
/// algorithm, or `XTCE_DYN_STATUS_ARGUMENT`.
#[ffi_export]
pub fn xtce_dyn_set_time_from(
    m: &mut xtce_dyn_mission,
    name: Option<char_p::Ref<'_>>,
    f: xtce_dyn_time_from_fn,
    ctx: *mut c_void,
    free: Option<xtce_dyn_free_fn>,
    why: c_slice::Mut<'_, u8>,
    why_len: Option<&mut usize>,
) -> xtce_dyn_result {
    let c = context(ctx, free);
    let a = Algorithm::time_from(move |b| {
        let (mut took, mut s) = (0, 0.0);
        f(c.ptr(), b.as_ptr(), b.len(), &mut took, &mut s).then_some((took, s))
    });
    set(m, name, a, Told::new(why, why_len))
}

/// Sets the function that encodes a time of a custom encoding.
///
/// # Arguments
///
/// * `m`       - The mission, used by no other thread and no stream.
/// * `name`    - The algorithm's name, NUL-terminated.
/// * `f`       - The function.
/// * `ctx`     - What `f` is given first.
/// * `free`    - What frees `ctx` once the mission no longer needs it,
///               or NULL.
/// * `why`     - Where the whole message goes on failure, naming the
///               algorithm.
/// * `why_len` - Where the bytes the message takes go, or NULL.
///
/// # Returns
///
/// Success, `XTCE_DYN_STATUS_LOOKUP` if the mission has no such
/// algorithm, or `XTCE_DYN_STATUS_ARGUMENT`.
#[ffi_export]
pub fn xtce_dyn_set_time_to(
    m: &mut xtce_dyn_mission,
    name: Option<char_p::Ref<'_>>,
    f: xtce_dyn_time_to_fn,
    ctx: *mut c_void,
    free: Option<xtce_dyn_free_fn>,
    why: c_slice::Mut<'_, u8>,
    why_len: Option<&mut usize>,
) -> xtce_dyn_result {
    let c = context(ctx, free);
    let a = Algorithm::time_to(move |s, o| {
        let mut made = 0;
        f(c.ptr(), s, o.as_mut_ptr(), o.len(), &mut made).then_some(made)
    });
    set(m, name, a, Told::new(why, why_len))
}

/// The buffers that the stream decoders the application supplies give
/// what they decode to, through `xtce_dyn_emit`.
#[derive(Default)]
struct Sinks {
    /// One for each decoder running on the thread, the innermost last.
    live: Vec<Vec<u8>>,
    /// Those not in use, kept for the next decoder, so that decoding
    /// allocates nothing once they are large enough.
    spare: Vec<Vec<u8>>,
}

thread_local! {
    /// The thread's buffers for stream decoders.
    static SINKS: RefCell<Sinks> = RefCell::new(Sinks::default());
}

/// Gives bytes a CustomStream's DecodingAlgorithm decodes: called by the
/// function given to `xtce_dyn_set_stream_decode`, while it runs and on
/// its thread, with each piece, in order.
///
/// # Arguments
///
/// * `data` - The piece.
///
/// # Returns
///
/// Whether a decoding algorithm is running on the thread to take them;
/// they are dropped if not.
#[ffi_export]
pub fn xtce_dyn_emit(data: c_slice::Ref<'_, u8>) -> bool {
    SINKS.with(|s| match s.borrow_mut().live.last_mut() {
        Some(b) => {
            b.extend_from_slice(data.as_slice());
            true
        }
        None => false,
    })
}

/// Runs a stream decoder the application supplies, collecting what it
/// gives `xtce_dyn_emit`.
///
/// # Arguments
///
/// * `run` - Calls the decoder, which returns whether it could decode
///           the bytes.
/// * `out` - Given what it decoded, even when it then failed, as a
///           decoder in Rust gives its bytes as it goes.
///
/// # Returns
///
/// What the decoder returned.
fn decode_stream(
    run: impl FnOnce() -> bool,
    out: &mut dyn FnMut(&[u8]),
) -> bool {
    SINKS.with(|s| {
        let mut s = s.borrow_mut();
        let b = s.spare.pop().unwrap_or_default();
        s.live.push(b);
    });
    let decoded = run();
    let b = SINKS.with(|s| s.borrow_mut().live.pop());
    let Some(mut b) = b else { return decoded };
    if !b.is_empty() {
        out(&b);
    }
    b.clear();
    SINKS.with(|s| s.borrow_mut().spare.push(b));
    decoded
}

/// Sets the function of a CustomStream's DecodingAlgorithm, which gives
/// what it decodes to `xtce_dyn_emit`.
///
/// # Arguments
///
/// * `m`       - The mission, used by no other thread and no stream.
/// * `name`    - The algorithm's name, NUL-terminated.
/// * `f`       - The function.
/// * `ctx`     - What `f` is given first.
/// * `free`    - What frees `ctx` once the mission no longer needs it,
///               or NULL.
/// * `why`     - Where the whole message goes on failure, naming the
///               algorithm.
/// * `why_len` - Where the bytes the message takes go, or NULL.
///
/// # Returns
///
/// Success, `XTCE_DYN_STATUS_LOOKUP` if the mission has no such
/// algorithm, or `XTCE_DYN_STATUS_ARGUMENT`.
#[ffi_export]
pub fn xtce_dyn_set_stream_decode(
    m: &mut xtce_dyn_mission,
    name: Option<char_p::Ref<'_>>,
    f: xtce_dyn_stream_decode_fn,
    ctx: *mut c_void,
    free: Option<xtce_dyn_free_fn>,
    why: c_slice::Mut<'_, u8>,
    why_len: Option<&mut usize>,
) -> xtce_dyn_result {
    let c = context(ctx, free);
    let a = Algorithm::stream_decode(move |b, out| {
        decode_stream(|| f(c.ptr(), b.as_ptr(), b.len()), out)
    });
    set(m, name, a, Told::new(why, why_len))
}

/// Sets the function of a stream's InvertAlgorithm.
///
/// # Arguments
///
/// * `m`       - The mission, used by no other thread and no stream.
/// * `name`    - The algorithm's name, NUL-terminated.
/// * `f`       - The function.
/// * `ctx`     - What `f` is given first.
/// * `free`    - What frees `ctx` once the mission no longer needs it,
///               or NULL.
/// * `why`     - Where the whole message goes on failure, naming the
///               algorithm.
/// * `why_len` - Where the bytes the message takes go, or NULL.
///
/// # Returns
///
/// Success, `XTCE_DYN_STATUS_LOOKUP` if the mission has no such
/// algorithm, or `XTCE_DYN_STATUS_ARGUMENT`.
#[ffi_export]
pub fn xtce_dyn_set_bit_invert(
    m: &mut xtce_dyn_mission,
    name: Option<char_p::Ref<'_>>,
    f: xtce_dyn_bit_invert_fn,
    ctx: *mut c_void,
    free: Option<xtce_dyn_free_fn>,
    why: c_slice::Mut<'_, u8>,
    why_len: Option<&mut usize>,
) -> xtce_dyn_result {
    let c = context(ctx, free);
    let a = Algorithm::bit_invert(move |b| {
        let mut out = 0u8;
        f(c.ptr(), b, &mut out).then_some(out)
    });
    set(m, name, a, Told::new(why, why_len))
}

/// Sets the function of a custom checksum whose InputSet has inputs,
/// which the function is given.
///
/// # Arguments
///
/// * `m`       - The mission, used by no other thread and no stream.
/// * `name`    - The algorithm's name, NUL-terminated.
/// * `f`       - The function.
/// * `ctx`     - What `f` is given first.
/// * `free`    - What frees `ctx` once the mission no longer needs it,
///               or NULL.
/// * `why`     - Where the whole message goes on failure, naming the
///               algorithm.
/// * `why_len` - Where the bytes the message takes go, or NULL.
///
/// # Returns
///
/// Success, `XTCE_DYN_STATUS_LOOKUP` if the mission has no such
/// algorithm or it has no inputs, or `XTCE_DYN_STATUS_ARGUMENT`.
#[ffi_export]
pub fn xtce_dyn_set_checksum_in(
    m: &mut xtce_dyn_mission,
    name: Option<char_p::Ref<'_>>,
    f: xtce_dyn_checksum_in_fn,
    ctx: *mut c_void,
    free: Option<xtce_dyn_free_fn>,
    why: c_slice::Mut<'_, u8>,
    why_len: Option<&mut usize>,
) -> xtce_dyn_result {
    let c = context(ctx, free);
    let a = Algorithm::checksum_in(move |x, d, s, e| {
        c.call_in(x, |c, i| {
            let mut out = 0u64;
            f(c, i, d.as_ptr(), d.len(), s, e, &mut out).then_some(out)
        })
    });
    set(m, name, a, Told::new(why, why_len))
}

/// Sets the function of a binary data's FromBinaryTransformAlgorithm
/// whose InputSet has inputs, which the function is given.
///
/// # Arguments
///
/// * `m`       - The mission, used by no other thread and no stream.
/// * `name`    - The algorithm's name, NUL-terminated.
/// * `f`       - The function.
/// * `ctx`     - What `f` is given first.
/// * `free`    - What frees `ctx` once the mission no longer needs it,
///               or NULL.
/// * `why`     - Where the whole message goes on failure, naming the
///               algorithm.
/// * `why_len` - Where the bytes the message takes go, or NULL.
///
/// # Returns
///
/// Success, `XTCE_DYN_STATUS_LOOKUP` if the mission has no such
/// algorithm or it has no inputs, or `XTCE_DYN_STATUS_ARGUMENT`.
#[ffi_export]
pub fn xtce_dyn_set_binary_from_in(
    m: &mut xtce_dyn_mission,
    name: Option<char_p::Ref<'_>>,
    f: xtce_dyn_binary_from_in_fn,
    ctx: *mut c_void,
    free: Option<xtce_dyn_free_fn>,
    why: c_slice::Mut<'_, u8>,
    why_len: Option<&mut usize>,
) -> xtce_dyn_result {
    let c = context(ctx, free);
    let a = Algorithm::binary_from_in(move |x, b, o| {
        let (mut took, mut made) = (0, 0);
        let (op, ol) = (o.as_mut_ptr(), o.len());
        c.call_in(x, |c, i| {
            f(c, i, b.as_ptr(), b.len(), op, ol, &mut took, &mut made)
        })
        .then_some((took, made))
    });
    set(m, name, a, Told::new(why, why_len))
}

/// Sets the function of a binary data's ToBinaryTransformAlgorithm whose
/// InputSet has inputs, which the function is given.
///
/// # Arguments
///
/// * `m`       - The mission, used by no other thread and no stream.
/// * `name`    - The algorithm's name, NUL-terminated.
/// * `f`       - The function.
/// * `ctx`     - What `f` is given first.
/// * `free`    - What frees `ctx` once the mission no longer needs it,
///               or NULL.
/// * `why`     - Where the whole message goes on failure, naming the
///               algorithm.
/// * `why_len` - Where the bytes the message takes go, or NULL.
///
/// # Returns
///
/// Success, `XTCE_DYN_STATUS_LOOKUP` if the mission has no such
/// algorithm or it has no inputs, or `XTCE_DYN_STATUS_ARGUMENT`.
#[ffi_export]
pub fn xtce_dyn_set_binary_to_in(
    m: &mut xtce_dyn_mission,
    name: Option<char_p::Ref<'_>>,
    f: xtce_dyn_binary_to_in_fn,
    ctx: *mut c_void,
    free: Option<xtce_dyn_free_fn>,
    why: c_slice::Mut<'_, u8>,
    why_len: Option<&mut usize>,
) -> xtce_dyn_result {
    let c = context(ctx, free);
    let a = Algorithm::binary_to_in(move |x, b, o| {
        let mut made = 0;
        let (op, ol) = (o.as_mut_ptr(), o.len());
        c.call_in(x, |c, i| f(c, i, b.as_ptr(), b.len(), op, ol, &mut made))
            .then_some(made)
    });
    set(m, name, a, Told::new(why, why_len))
}

/// Sets the function that decodes a time of a custom encoding whose
/// InputSet has inputs, which the function is given.
///
/// # Arguments
///
/// * `m`       - The mission, used by no other thread and no stream.
/// * `name`    - The algorithm's name, NUL-terminated.
/// * `f`       - The function.
/// * `ctx`     - What `f` is given first.
/// * `free`    - What frees `ctx` once the mission no longer needs it,
///               or NULL.
/// * `why`     - Where the whole message goes on failure, naming the
///               algorithm.
/// * `why_len` - Where the bytes the message takes go, or NULL.
///
/// # Returns
///
/// Success, `XTCE_DYN_STATUS_LOOKUP` if the mission has no such
/// algorithm or it has no inputs, or `XTCE_DYN_STATUS_ARGUMENT`.
#[ffi_export]
pub fn xtce_dyn_set_time_from_in(
    m: &mut xtce_dyn_mission,
    name: Option<char_p::Ref<'_>>,
    f: xtce_dyn_time_from_in_fn,
    ctx: *mut c_void,
    free: Option<xtce_dyn_free_fn>,
    why: c_slice::Mut<'_, u8>,
    why_len: Option<&mut usize>,
) -> xtce_dyn_result {
    let c = context(ctx, free);
    let a = Algorithm::time_from_in(move |x, b| {
        let (mut took, mut s) = (0, 0.0);
        c.call_in(x, |c, i| f(c, i, b.as_ptr(), b.len(), &mut took, &mut s))
            .then_some((took, s))
    });
    set(m, name, a, Told::new(why, why_len))
}

/// Sets the function that encodes a time of a custom encoding whose
/// InputSet has inputs, which the function is given.
///
/// # Arguments
///
/// * `m`       - The mission, used by no other thread and no stream.
/// * `name`    - The algorithm's name, NUL-terminated.
/// * `f`       - The function.
/// * `ctx`     - What `f` is given first.
/// * `free`    - What frees `ctx` once the mission no longer needs it,
///               or NULL.
/// * `why`     - Where the whole message goes on failure, naming the
///               algorithm.
/// * `why_len` - Where the bytes the message takes go, or NULL.
///
/// # Returns
///
/// Success, `XTCE_DYN_STATUS_LOOKUP` if the mission has no such
/// algorithm or it has no inputs, or `XTCE_DYN_STATUS_ARGUMENT`.
#[ffi_export]
pub fn xtce_dyn_set_time_to_in(
    m: &mut xtce_dyn_mission,
    name: Option<char_p::Ref<'_>>,
    f: xtce_dyn_time_to_in_fn,
    ctx: *mut c_void,
    free: Option<xtce_dyn_free_fn>,
    why: c_slice::Mut<'_, u8>,
    why_len: Option<&mut usize>,
) -> xtce_dyn_result {
    let c = context(ctx, free);
    let a = Algorithm::time_to_in(move |x, s, o| {
        let mut made = 0;
        c.call_in(x, |c, i| f(c, i, s, o.as_mut_ptr(), o.len(), &mut made))
            .then_some(made)
    });
    set(m, name, a, Told::new(why, why_len))
}

/// Sets the function of a CustomStream's DecodingAlgorithm whose
/// InputSet has inputs, which the function is given.
///
/// # Arguments
///
/// * `m`       - The mission, used by no other thread and no stream.
/// * `name`    - The algorithm's name, NUL-terminated.
/// * `f`       - The function.
/// * `ctx`     - What `f` is given first.
/// * `free`    - What frees `ctx` once the mission no longer needs it,
///               or NULL.
/// * `why`     - Where the whole message goes on failure, naming the
///               algorithm.
/// * `why_len` - Where the bytes the message takes go, or NULL.
///
/// # Returns
///
/// Success, `XTCE_DYN_STATUS_LOOKUP` if the mission has no such
/// algorithm or it has no inputs, or `XTCE_DYN_STATUS_ARGUMENT`.
#[ffi_export]
pub fn xtce_dyn_set_stream_decode_in(
    m: &mut xtce_dyn_mission,
    name: Option<char_p::Ref<'_>>,
    f: xtce_dyn_stream_decode_in_fn,
    ctx: *mut c_void,
    free: Option<xtce_dyn_free_fn>,
    why: c_slice::Mut<'_, u8>,
    why_len: Option<&mut usize>,
) -> xtce_dyn_result {
    let c = context(ctx, free);
    let a = Algorithm::stream_decode_in(move |x, b, out| {
        c.call_in(x, |c, i| {
            decode_stream(|| f(c, i, b.as_ptr(), b.len()), out)
        })
    });
    set(m, name, a, Told::new(why, why_len))
}

/// Sets the function of a stream's InvertAlgorithm whose InputSet has
/// inputs, which the function is given.
///
/// # Arguments
///
/// * `m`       - The mission, used by no other thread and no stream.
/// * `name`    - The algorithm's name, NUL-terminated.
/// * `f`       - The function.
/// * `ctx`     - What `f` is given first.
/// * `free`    - What frees `ctx` once the mission no longer needs it,
///               or NULL.
/// * `why`     - Where the whole message goes on failure, naming the
///               algorithm.
/// * `why_len` - Where the bytes the message takes go, or NULL.
///
/// # Returns
///
/// Success, `XTCE_DYN_STATUS_LOOKUP` if the mission has no such
/// algorithm or it has no inputs, or `XTCE_DYN_STATUS_ARGUMENT`.
#[ffi_export]
pub fn xtce_dyn_set_bit_invert_in(
    m: &mut xtce_dyn_mission,
    name: Option<char_p::Ref<'_>>,
    f: xtce_dyn_bit_invert_in_fn,
    ctx: *mut c_void,
    free: Option<xtce_dyn_free_fn>,
    why: c_slice::Mut<'_, u8>,
    why_len: Option<&mut usize>,
) -> xtce_dyn_result {
    let c = context(ctx, free);
    let a = Algorithm::bit_invert_in(move |x, b| {
        let mut out = 0u8;
        c.call_in(x, |c, i| f(c, i, b, &mut out)).then_some(out)
    });
    set(m, name, a, Told::new(why, why_len))
}

// --- stores and scratches ----------------------------------------------

/// Gives the room packing any of a mission's packets needs: the most
/// bytes any of its concrete containers and meta-commands takes. Every
/// one has a most: a string or binary value whose document gives it no
/// maximum size is bounded by the mission's maximum field size.
///
/// # Arguments
///
/// * `m` - The mission.
///
/// # Returns
///
/// The bytes.
fn pack_room(m: &Mission) -> usize {
    let (id, _) = Mission::space_system_raw(m.top());
    (0..)
        .map_while(|i| m.node_from_raw(id, i))
        .filter_map(|n| m.max_bytes(n))
        .max()
        .unwrap_or(0)
}

/// Gives the room for the bytes of a wide integer, of
/// `XTCE_DYN_KIND_BIG`, that getting a slot's value or raw value gives:
/// 16, an `i128`'s, when an `i128` holds every value of its type, which
/// it does of a signed one of up to 128 bits; else the bytes of a
/// [`WideInt`].
///
/// # Arguments
///
/// * `m` - The mission.
///
/// # Returns
///
/// The bytes: none if no slot's value or raw value is an integer of
/// more than 64 bits.
fn wide_room(m: &Mission) -> usize {
    let (id, _) = Mission::space_system_raw(m.top());
    let mut room = 0;
    for s in (0..).map_while(|i| m.slot_from_raw(id, i)) {
        let t = m.slot_type(s);
        let raw = tcsxtce_parse::dynxtce::interp::raw_type(t.model());
        room = room.max(int_room(t.model())).max(int_room(&raw));
    }
    room
}

/// Gives the room for the bytes of a value of a type, as a C datum of
/// `XTCE_DYN_KIND_BIG` gives them.
///
/// # Arguments
///
/// * `v` - The type.
///
/// # Returns
///
/// None for a type that isn't an integer of more than 64 bits; 16, an
/// `i128`'s, when an `i128` holds every value of it, which it does of a
/// signed one; else the [`WIDE_BYTES`] bytes of a [`WideInt`], for an
/// unsigned one, whose values reach 2^128 - 1.
fn int_room(v: &VType) -> usize {
    if v.kind != "int" || !v.wide() {
        0
    } else if v.signed() {
        16
    } else {
        WIDE_BYTES
    }
}

/// Makes a store of a mission's values, with no value set, and with all
/// the room packing the mission's packets and getting its values need,
/// so that neither allocates.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `out` - Where the store goes, to free with `xtce_dyn_store_free`;
///           NULL on failure.
///
/// # Returns
///
/// Success, or `XTCE_DYN_STATUS_INTERNAL`.
#[ffi_export]
pub fn xtce_dyn_store_new(
    m: &xtce_dyn_mission,
    out: Out<'_, Option<repr_c::Box<xtce_dyn_store>>>,
) -> xtce_dyn_result {
    let out = out.write(None);
    guard(move || {
        *out = Some(
            Box::new(xtce_dyn_store {
                s: m.m.store(),
                mission: number(&m.m),
                out: Buffer::with_capacity(pack_room(&m.m)),
                wide: vec![0; wide_room(&m.m)].into_boxed_slice(),
            })
            .into(),
        );
        OK
    })
}

/// Frees a store.
///
/// # Arguments
///
/// * `s` - The store, or NULL.
#[ffi_export]
pub fn xtce_dyn_store_free(s: Option<repr_c::Box<xtce_dyn_store>>) {
    drop(s);
}

/// Makes a scratch, which unpacking decodes a packet into.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `out` - Where the scratch goes, to free with `xtce_dyn_scratch_free`;
///           NULL on failure.
///
/// # Returns
///
/// Success, or `XTCE_DYN_STATUS_INTERNAL`.
#[ffi_export]
pub fn xtce_dyn_scratch_new(
    m: &xtce_dyn_mission,
    out: Out<'_, Option<repr_c::Box<xtce_dyn_scratch>>>,
) -> xtce_dyn_result {
    let out = out.write(None);
    guard(move || {
        *out = Some(Box::new(xtce_dyn_scratch { s: m.m.scratch() }).into());
        OK
    })
}

/// Frees a scratch.
///
/// # Arguments
///
/// * `s` - The scratch, or NULL.
#[ffi_export]
pub fn xtce_dyn_scratch_free(s: Option<repr_c::Box<xtce_dyn_scratch>>) {
    drop(s);
}

/// Unpacks a packet of a container or meta-command, or of the one of
/// those derived from it that it is, into a scratch.
///
/// # Arguments
///
/// * `m`       - The mission.
/// * `n`       - The container or meta-command.
/// * `data`    - The packet.
/// * `scratch` - Where its values go.
/// * `out`     - Where the node it turned out to be goes, or NULL.
///
/// # Returns
///
/// Success, `XTCE_DYN_STATUS_PACKET`, `XTCE_DYN_STATUS_UNSUPPORTED` or
/// `XTCE_DYN_STATUS_ARGUMENT`.
#[ffi_export]
pub fn xtce_dyn_unpack(
    m: &xtce_dyn_mission,
    n: xtce_dyn_node,
    data: c_slice::Ref<'_, u8>,
    scratch: &mut xtce_dyn_scratch,
    out: Option<&mut xtce_dyn_node>,
) -> xtce_dyn_result {
    guard(|| {
        let Some(n) = node(&m.m, n) else {
            return FOREIGN;
        };
        match m.m.unpack(n, data.as_slice(), &mut scratch.s) {
            Ok(got) => {
                if let Some(out) = out {
                    *out = c_node(got);
                }
                OK
            }
            Err(e) => run_error(&m.m, &e, Some(n)),
        }
    })
}

/// Recognises and unpacks a packet from a container or meta-command,
/// abstract or not, into a scratch: the first of those derived from it
/// whose criteria match, or the node itself where none does, as
/// `Mission::classify` gives it.
///
/// # Arguments
///
/// * `m`       - The mission.
/// * `n`       - The container or meta-command to start from.
/// * `data`    - The packet.
/// * `scratch` - Where its values go.
/// * `out`     - Where the node it turned out to be goes, or NULL.
///
/// # Returns
///
/// Success, `XTCE_DYN_STATUS_PACKET`, `XTCE_DYN_STATUS_UNSUPPORTED` or
/// `XTCE_DYN_STATUS_ARGUMENT`.
#[ffi_export]
pub fn xtce_dyn_classify(
    m: &xtce_dyn_mission,
    n: xtce_dyn_node,
    data: c_slice::Ref<'_, u8>,
    scratch: &mut xtce_dyn_scratch,
    out: Option<&mut xtce_dyn_node>,
) -> xtce_dyn_result {
    guard(|| {
        let Some(n) = node(&m.m, n) else {
            return FOREIGN;
        };
        match m.m.classify(n, data.as_slice(), &mut scratch.s) {
            Ok(got) => {
                if let Some(out) = out {
                    *out = c_node(got);
                }
                OK
            }
            Err(e) => run_error(&m.m, &e, Some(n)),
        }
    })
}

/// Gives how many containers a packet of a container also is, under
/// `--resolve-open non-abstract-base:both`.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `n` - The container.
///
/// # Returns
///
/// The count: 0 under the other readings, or for another mission's
/// node.
#[ffi_export]
pub fn xtce_dyn_also_count(m: &xtce_dyn_mission, n: xtce_dyn_node) -> usize {
    node(&m.m, n).map_or(0, |n| m.m.also(n).count())
}

/// Gives one of the containers a packet of a container also is, under
/// `--resolve-open non-abstract-base:both`: the bases it derives from
/// that aren't abstract, nearest first.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `n` - The container.
/// * `i` - Its place in the list.
///
/// # Returns
///
/// The container, which is no node of the mission if `i` is past the
/// end.
#[ffi_export]
pub fn xtce_dyn_also(
    m: &xtce_dyn_mission,
    n: xtce_dyn_node,
    i: usize,
) -> xtce_dyn_node {
    match node(&m.m, n).and_then(|n| m.m.also(n).nth(i)) {
        Some(got) => c_node(got),
        None => xtce_dyn_node {
            mission: 0,
            index: usize::MAX,
        },
    }
}

/// Measures a packet of a container from its first bytes.
///
/// # Arguments
///
/// * `m`       - The mission.
/// * `n`       - The container.
/// * `data`    - The bytes so far.
/// * `scratch` - Working space.
/// * `what`    - Where what was found goes: an `XTCE_DYN_MEASURED_`
///               constant.
/// * `count`   - Where its count goes.
///
/// # Returns
///
/// Success, or a failure's result.
#[ffi_export]
pub fn xtce_dyn_measure(
    m: &xtce_dyn_mission,
    n: xtce_dyn_node,
    data: c_slice::Ref<'_, u8>,
    scratch: &mut xtce_dyn_scratch,
    what: Option<&mut xtce_dyn_measured>,
    count: Option<&mut usize>,
) -> xtce_dyn_result {
    guard(|| {
        let (Some(what), Some(count)) = (what, count) else {
            return NULL;
        };
        let Some(n) = node(&m.m, n) else {
            return FOREIGN;
        };
        match m.m.measure(n, data.as_slice(), &mut scratch.s) {
            Ok(got) => {
                (*what, *count) = match got {
                    Measured::Need(k) => (XTCE_DYN_MEASURED_NEED, k),
                    Measured::Length(k) => (XTCE_DYN_MEASURED_LENGTH, k),
                    Measured::Not | _ => (XTCE_DYN_MEASURED_NOT, 0),
                };
                OK
            }
            Err(e) => run_error(&m.m, &e, Some(n)),
        }
    })
}

/// Commits a scratch's values to a store.
///
/// # Arguments
///
/// * `s`       - The store.
/// * `scratch` - The scratch, unpacked into.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` for a scratch of another
/// mission; or `XTCE_DYN_STATUS_SET` with `XTCE_DYN_ERROR_SET_HELD_TWICE`,
/// the store left as it was, where the packet holds more than one value
/// of a parameter under `--resolve-open instance-zero:reject`.
#[ffi_export]
pub fn xtce_dyn_commit(
    s: &mut xtce_dyn_store,
    scratch: &xtce_dyn_scratch,
) -> xtce_dyn_result {
    guard(|| match s.s.commit(&scratch.s) {
        Ok(()) => OK,
        Err(e @ SetError::HeldTwice { .. }) => {
            set_error(XTCE_DYN_STATUS_SET, &e)
        }
        Err(e) => set_error(XTCE_DYN_STATUS_ARGUMENT, &e),
    })
}

/// Packs a packet of a container or meta-command from a store's values.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `n`   - The container or meta-command.
/// * `s`   - The store.
/// * `out` - Where the packet's bytes go: the store's, valid until it is
///           next packed with or freed.
///
/// # Returns
///
/// Success, `XTCE_DYN_STATUS_PACKET`, `XTCE_DYN_STATUS_UNSUPPORTED`,
/// `XTCE_DYN_STATUS_ARGUMENT`, or `XTCE_DYN_STATUS_INTERNAL` if the
/// packet may take more bytes than the store has room for, which its
/// mission's largest packet never does.
#[ffi_export]
pub fn xtce_dyn_pack<'a>(
    m: &xtce_dyn_mission,
    n: xtce_dyn_node,
    s: &'a mut xtce_dyn_store,
    out: Out<'a, c_slice::Ref<'a, u8>>,
) -> xtce_dyn_result {
    let Some(n) = node(&m.m, n) else {
        out.write(c_slice::Ref::from(&[][..]));
        return FOREIGN;
    };
    let s = &mut *s;
    // Rather than let the bytes grow: another mission's store is refused
    // by the packing.
    let mine = s.mission == Mission::node_raw(n).0;
    if mine && m.m.max_bytes(n).is_some_and(|b| b > s.out.capacity()) {
        out.write(c_slice::Ref::from(&[][..]));
        return fail(XTCE_DYN_STATUS_INTERNAL, XTCE_DYN_ERROR_NO_ROOM);
    }
    match m.m.pack(n, &s.s, &mut s.out) {
        Ok(b) => {
            out.write(b.into());
            OK
        }
        Err(e) => {
            out.write(c_slice::Ref::from(&[][..]));
            run_error(&m.m, &e, Some(n))
        }
    }
}

/// A datum of no bytes of the given kind.
///
/// # Arguments
///
/// * `kind` - Its kind.
///
/// # Returns
///
/// The datum, all else zero.
fn datum(kind: xtce_dyn_kind) -> xtce_dyn_datum<'static> {
    xtce_dyn_datum {
        kind,
        i: 0,
        f: 0.0,
        b: false,
        bytes: c_slice::Ref::from(&[][..]),
    }
}

/// Gives a Rust value as a C datum.
///
/// # Arguments
///
/// * `d`    - The value.
/// * `wide` - Where a wide integer's bytes go, at its start; touched only
///            for such an integer.
///
/// # Returns
///
/// The datum, which borrows from `d` and `wide`, or `None` for a wide
/// integer with too little room for its bytes, or a kind of value newer
/// than this interface, which C has no kind for. Callers can't tell the
/// two apart: getting a slot reports either as
/// `XTCE_DYN_ERROR_NO_ROOM_WIDE`, and a narrow value expected, as a
/// panic. No kind of `Datum` is newer than this interface today.
fn c_datum<'a>(d: Datum<'a>, wide: &'a mut [u8]) -> Option<xtce_dyn_datum<'a>> {
    let big = |w: &'a mut [u8], b: &[u8]| {
        let w = w.get_mut(..b.len())?;
        w.copy_from_slice(b);
        Some(xtce_dyn_datum {
            bytes: c_slice::Ref::from(&w[..]),
            ..datum(XTCE_DYN_KIND_BIG)
        })
    };
    Some(match d {
        Datum::Int(i) => match i64::try_from(i) {
            Ok(i) => xtce_dyn_datum {
                i,
                ..datum(XTCE_DYN_KIND_INT)
            },
            Err(_) => return big(wide, &i.to_le_bytes()),
        },
        Datum::Big(w) => return big(wide, &w.to_le_bytes()),
        // Two's complement, as wide as a `Big`'s bytes: the unsigned
        // value's bytes, then zeros for its sign.
        Datum::UInt(u) => {
            let mut b = [0u8; WIDE_BYTES];
            b[..16].copy_from_slice(&u.to_le_bytes());
            return big(wide, &b);
        }
        Datum::Float(f) => xtce_dyn_datum {
            f,
            ..datum(XTCE_DYN_KIND_FLOAT)
        },
        Datum::Time(f) => xtce_dyn_datum {
            f,
            ..datum(XTCE_DYN_KIND_TIME)
        },
        Datum::Enum(i) => xtce_dyn_datum {
            i: i as i64,
            ..datum(XTCE_DYN_KIND_ENUM)
        },
        Datum::Bool(b) => xtce_dyn_datum {
            b,
            ..datum(XTCE_DYN_KIND_BOOL)
        },
        Datum::Str(s) => xtce_dyn_datum {
            bytes: c_slice::Ref::from(s.as_bytes()),
            ..datum(XTCE_DYN_KIND_STR)
        },
        Datum::Binary(b) => xtce_dyn_datum {
            bytes: c_slice::Ref::from(b),
            ..datum(XTCE_DYN_KIND_BINARY)
        },
        // A kind of datum newer than this interface, which C can't hold.
        _ => return None,
    })
}

/// Gives a slot's value.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `s`   - The store.
/// * `h`   - The slot.
/// * `raw` - Whether to give the raw value rather than the engineering
///           one.
/// * `out` - Where the value goes; an integer 0 where none is given.
///
/// # Returns
///
/// Success, `XTCE_DYN_STATUS_ARGUMENT`, or `XTCE_DYN_STATUS_INTERNAL`;
/// and whether a value was given, an `XTCE_DYN_RAW_` constant, of which
/// only a raw value is ever `XTCE_DYN_RAW_NOT_YET_ENCODED`.
fn get<'a>(
    m: &xtce_dyn_mission,
    s: &'a mut xtce_dyn_store,
    h: xtce_dyn_slot,
    raw: bool,
    out: Out<'a, xtce_dyn_datum<'a>>,
) -> (xtce_dyn_result, xtce_dyn_raw_state) {
    let Some(h) = slot(&m.m, h) else {
        out.write(datum(XTCE_DYN_KIND_INT));
        return (FOREIGN, XTCE_DYN_RAW_UNSET);
    };
    let xtce_dyn_store { s, wide, .. } = s;
    let d = if raw {
        match s.get_raw(h) {
            RawValue::NotYetEncoded => {
                out.write(datum(XTCE_DYN_KIND_INT));
                return (OK, XTCE_DYN_RAW_NOT_YET_ENCODED);
            }
            r => r.value(),
        }
    } else {
        s.get(h)
    };
    match d.map(|d| c_datum(d, wide)) {
        Some(Some(c)) => {
            out.write(c);
            (OK, XTCE_DYN_RAW_VALUE)
        }
        Some(None) => {
            out.write(datum(XTCE_DYN_KIND_INT));
            let r = fail(XTCE_DYN_STATUS_INTERNAL, XTCE_DYN_ERROR_NO_ROOM_WIDE);
            (r, XTCE_DYN_RAW_UNSET)
        }
        None => {
            out.write(datum(XTCE_DYN_KIND_INT));
            (OK, XTCE_DYN_RAW_UNSET)
        }
    }
}

/// Gives a slot's engineering value.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `s`   - The store.
/// * `h`   - The slot.
/// * `out` - Where the value goes; its bytes are the store's, valid until
///           it next changes.
/// * `has` - Where whether the slot has a value goes, or NULL.
///
/// # Returns
///
/// Success, or `XTCE_DYN_STATUS_ARGUMENT`.
#[ffi_export]
pub fn xtce_dyn_store_get<'a>(
    m: &xtce_dyn_mission,
    s: &'a mut xtce_dyn_store,
    h: xtce_dyn_slot,
    out: Out<'a, xtce_dyn_datum<'a>>,
    has: Option<&mut bool>,
) -> xtce_dyn_result {
    let (r, state) = get(m, s, h, false, out);
    if let Some(has) = has {
        *has = state == XTCE_DYN_RAW_VALUE;
    }
    r
}

/// Gives a slot's raw value, as Rust's `Store::get_raw` does: what its
/// encoding holds, before calibration, such as a boolean's integer, 0 or
/// 1, or its text, and an enumeration's integer, or for a time held in
/// an integer or float encoding the count it holds, an integer or a
/// float. A calibrated value or a time set with `xtce_dyn_store_set`, or
/// holding its initialValue, has none until a packet holding it is
/// unpacked into the store or a raw value is set: `state` says
/// `XTCE_DYN_RAW_NOT_YET_ENCODED`, which is not a fault.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `s`     - The store.
/// * `h`     - The slot.
/// * `out`   - Where the value goes; its bytes are the store's, valid
///             until it next changes.
/// * `state` - Where whether the slot has a raw value goes, an
///             `XTCE_DYN_RAW_` constant, or NULL.
///
/// # Returns
///
/// Success, or `XTCE_DYN_STATUS_ARGUMENT`.
#[ffi_export]
pub fn xtce_dyn_store_get_raw<'a>(
    m: &xtce_dyn_mission,
    s: &'a mut xtce_dyn_store,
    h: xtce_dyn_slot,
    out: Out<'a, xtce_dyn_datum<'a>>,
    state: Option<&mut xtce_dyn_raw_state>,
) -> xtce_dyn_result {
    let (r, got) = get(m, s, h, true, out);
    if let Some(state) = state {
        *state = got;
    }
    r
}

/// Gives the value a slot of a node must hold: the constant an argument
/// assignment or an `==` restriction criterion gives it, whether packing
/// writes that value or checks it.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `node` - The container or meta-command.
/// * `h`    - The slot.
/// * `out`  - Where the value goes; its bytes are the mission's, valid
///            while it lives.
/// * `has`  - Where whether something fixes the slot goes, or NULL.
///
/// # Returns
///
/// Success, or `XTCE_DYN_STATUS_ARGUMENT` for a handle that isn't the
/// mission's.
#[ffi_export]
pub fn xtce_dyn_required<'a>(
    m: &'a xtce_dyn_mission,
    node: xtce_dyn_node,
    h: xtce_dyn_slot,
    out: Out<'a, xtce_dyn_datum<'a>>,
    has: Option<&mut bool>,
) -> xtce_dyn_result {
    let mut found = false;
    let r = match (self::node(&m.m, node), slot(&m.m, h)) {
        (Some(n), Some(h)) => {
            let wide = m.m.required_wide(n, h);
            match (m.m.required(n, h), wide) {
                (Some(_), Some(b)) => {
                    out.write(xtce_dyn_datum {
                        bytes: c_slice::Ref::from(b),
                        ..datum(XTCE_DYN_KIND_BIG)
                    });
                    found = true;
                }
                (Some(d), None) => {
                    // Not wide, so it needs no room of its own.
                    let c = c_datum(d, &mut []).expect("a narrow value");
                    out.write(c);
                    found = true;
                }
                (None, _) => {
                    out.write(datum(XTCE_DYN_KIND_INT));
                }
            }
            OK
        }
        _ => {
            out.write(datum(XTCE_DYN_KIND_INT));
            FOREIGN
        }
    };
    if let Some(has) = has {
        *has = found;
    }
    r
}

/// Gives a C datum as a Rust value.
///
/// # Arguments
///
/// * `d` - The datum.
///
/// # Returns
///
/// The value; a wide integer of up to 16 bytes is given as an `Int`.
///
/// # Errors
///
/// A string not of UTF-8, a wide integer of no bytes or more than 16, or
/// a kind that isn't one.
fn rust_datum<'a>(d: &xtce_dyn_datum<'a>) -> Result<Datum<'a>, SetError> {
    let b = d.bytes.as_slice();
    Ok(match d.kind {
        XTCE_DYN_KIND_INT => Datum::Int(d.i as i128),
        XTCE_DYN_KIND_ENUM => Datum::Enum(d.i as i128),
        XTCE_DYN_KIND_FLOAT => Datum::Float(d.f),
        XTCE_DYN_KIND_TIME => Datum::Time(d.f),
        XTCE_DYN_KIND_BOOL => Datum::Bool(d.b),
        XTCE_DYN_KIND_BINARY => Datum::Binary(b),
        XTCE_DYN_KIND_STR => match std::str::from_utf8(b) {
            Ok(t) => Datum::Str(t),
            Err(_) => {
                return Err(SetError::Kind {
                    want: "a string of UTF-8",
                })
            }
        },
        XTCE_DYN_KIND_BIG => {
            let Some(&last) = b.last().filter(|_| b.len() <= 16) else {
                return Err(SetError::OutOfRange);
            };
            // Sign-extended to 128 bits, least significant byte first.
            let fill = if last & 0x80 != 0 { 0xff } else { 0 };
            let mut le = [fill; 16];
            le[..b.len()].copy_from_slice(b);
            Datum::Int(i128::from_le_bytes(le))
        }
        _ => {
            return Err(SetError::Kind {
                want: "a datum of a known kind",
            })
        }
    })
}

/// Gives a value a C caller gives as Rust's, a wide integer of more than
/// 16 bytes among them.
///
/// # Arguments
///
/// * `d`    - The value.
/// * `wide` - Where a wide integer of more than 16 bytes is kept, for the
///            value to borrow.
///
/// # Returns
///
/// The value.
///
/// # Errors
///
/// The result of `XTCE_DYN_STATUS_SET` that says why it isn't one.
pub(crate) fn given_value<'a>(
    d: &xtce_dyn_datum<'a>,
    wide: &'a mut Option<WideInt>,
) -> Result<Datum<'a>, xtce_dyn_result> {
    if d.kind == XTCE_DYN_KIND_BIG && d.bytes.len() > 16 {
        let w = tcsxtce_parse::dynxtce::from_le_bytes(d.bytes.as_slice())
            .ok_or(fail(XTCE_DYN_STATUS_SET, XTCE_DYN_ERROR_TOO_WIDE))?;
        Ok(Datum::Big(wide.insert(w)))
    } else {
        rust_datum(d).map_err(|e| set_error(XTCE_DYN_STATUS_SET, &e))
    }
}

/// Sets a slot's value.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `s`   - The store.
/// * `h`   - The slot.
/// * `raw` - Whether the value is raw rather than engineering.
/// * `d`   - The value.
///
/// # Returns
///
/// Success, `XTCE_DYN_STATUS_SET` if the value can't be the slot's, or
/// `XTCE_DYN_STATUS_ARGUMENT`.
fn put_value(
    m: &xtce_dyn_mission,
    s: &mut xtce_dyn_store,
    h: xtce_dyn_slot,
    raw: bool,
    d: &xtce_dyn_datum<'_>,
) -> xtce_dyn_result {
    guard(|| {
        let Some(h) = slot(&m.m, h) else {
            return FOREIGN;
        };
        let mut wide = None;
        let datum = match given_value(d, &mut wide) {
            Ok(v) => v,
            Err(r) => return r,
        };
        let r = if raw {
            s.s.set_raw(h, datum)
        } else {
            s.s.set(h, datum)
        };
        match r {
            Ok(()) => OK,
            Err(e @ SetError::Range { .. }) => xtce_dyn_result {
                mission: number(&m.m),
                at: Mission::slot_raw(h).1,
                ..set_error(XTCE_DYN_STATUS_SET, &e)
            },
            Err(e) => set_error(XTCE_DYN_STATUS_SET, &e),
        }
    })
}

/// Sets a slot's engineering value.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `s` - The store.
/// * `h` - The slot.
/// * `d` - The value.
///
/// # Returns
///
/// Success, `XTCE_DYN_STATUS_SET` if the value can't be the slot's, or
/// `XTCE_DYN_STATUS_ARGUMENT`.
#[ffi_export]
pub fn xtce_dyn_store_set<'a>(
    m: &xtce_dyn_mission,
    s: &mut xtce_dyn_store,
    h: xtce_dyn_slot,
    d: &'a xtce_dyn_datum<'a>,
) -> xtce_dyn_result {
    put_value(m, s, h, false, d)
}

/// Sets a slot's raw value, which packing writes as it is, not
/// calibrated; the slot has no engineering value until one is set or
/// unpacked. The value is checked against its encoding and, unless
/// `xtce_dyn_store_skip_raw_range_check` turned that off, against the
/// type's valid ranges, as Rust's `Store::set_raw` says.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `s` - The store.
/// * `h` - The slot.
/// * `d` - The value.
///
/// # Returns
///
/// Success, `XTCE_DYN_STATUS_SET` if the value can't be the slot's, such
/// as one outside the valid ranges, or `XTCE_DYN_STATUS_ARGUMENT`.
#[ffi_export]
pub fn xtce_dyn_store_set_raw<'a>(
    m: &xtce_dyn_mission,
    s: &mut xtce_dyn_store,
    h: xtce_dyn_slot,
    d: &'a xtce_dyn_datum<'a>,
) -> xtce_dyn_result {
    put_value(m, s, h, true, d)
}

/// Says whether a store checks a raw value set with
/// `xtce_dyn_store_set_raw` against its type's valid ranges, when it is
/// set and when it is packed. The check is made by default; skipping it
/// is the only way to send a raw value outside them. The check against
/// the value's encoding is made all the same.
///
/// # Arguments
///
/// * `s`    - The store.
/// * `skip` - True to skip the check, false to make it again.
#[ffi_export]
pub fn xtce_dyn_store_skip_raw_range_check(s: &mut xtce_dyn_store, skip: bool) {
    s.s.skip_raw_range_check(skip);
}

/// Says whether a store skips the check of raw values against their
/// valid ranges (see `xtce_dyn_store_skip_raw_range_check`).
///
/// # Arguments
///
/// * `s` - The store.
///
/// # Returns
///
/// True if it skips the check.
#[ffi_export]
pub fn xtce_dyn_store_skips_raw_range_check(s: &xtce_dyn_store) -> bool {
    s.s.skips_raw_range_check()
}

/// Clears a slot's value.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `s` - The store.
/// * `h` - The slot; one that isn't the mission's does nothing.
#[ffi_export]
pub fn xtce_dyn_store_clear(
    m: &xtce_dyn_mission,
    s: &mut xtce_dyn_store,
    h: xtce_dyn_slot,
) {
    if let Some(h) = slot(&m.m, h) {
        s.s.clear(h);
    }
}

/// Makes a datum of an integer.
///
/// # Arguments
///
/// * `i` - The integer.
///
/// # Returns
///
/// The datum.
#[ffi_export]
pub fn xtce_dyn_int_datum(i: i64) -> xtce_dyn_datum<'static> {
    xtce_dyn_datum {
        i,
        ..datum(XTCE_DYN_KIND_INT)
    }
}

/// Makes a datum of an enumeration's value.
///
/// # Arguments
///
/// * `i` - The value.
///
/// # Returns
///
/// The datum.
#[ffi_export]
pub fn xtce_dyn_enum_datum(i: i64) -> xtce_dyn_datum<'static> {
    xtce_dyn_datum {
        i,
        ..datum(XTCE_DYN_KIND_ENUM)
    }
}

/// Makes a datum of a float.
///
/// # Arguments
///
/// * `f` - The float.
///
/// # Returns
///
/// The datum.
#[ffi_export]
pub fn xtce_dyn_float_datum(f: f64) -> xtce_dyn_datum<'static> {
    xtce_dyn_datum {
        f,
        ..datum(XTCE_DYN_KIND_FLOAT)
    }
}

/// Makes a datum of a time.
///
/// # Arguments
///
/// * `f` - The time in seconds.
///
/// # Returns
///
/// The datum.
#[ffi_export]
pub fn xtce_dyn_time_datum(f: f64) -> xtce_dyn_datum<'static> {
    xtce_dyn_datum {
        f,
        ..datum(XTCE_DYN_KIND_TIME)
    }
}

/// Makes a datum of a boolean.
///
/// # Arguments
///
/// * `b` - The boolean.
///
/// # Returns
///
/// The datum.
#[ffi_export]
pub fn xtce_dyn_bool_datum(b: bool) -> xtce_dyn_datum<'static> {
    xtce_dyn_datum {
        b,
        ..datum(XTCE_DYN_KIND_BOOL)
    }
}

/// Makes a datum of bytes: a string, binary data or a wide integer.
///
/// # Arguments
///
/// * `kind`  - `XTCE_DYN_KIND_STR`, `XTCE_DYN_KIND_BINARY` or
///             `XTCE_DYN_KIND_BIG`.
/// * `bytes` - The bytes, which the datum borrows.
///
/// # Returns
///
/// The datum.
#[ffi_export]
pub fn xtce_dyn_bytes_datum<'a>(
    kind: xtce_dyn_kind,
    bytes: c_slice::Ref<'a, u8>,
) -> xtce_dyn_datum<'a> {
    xtce_dyn_datum {
        bytes,
        ..datum(kind)
    }
}

// --- alarms and algorithms ---------------------------------------------

/// Called with each alarm's level: its value's name from XTCE names, `[]`
/// where each index goes, `len` bytes without a NUL; its indices, `rank`
/// of them, as XTCE numbers them; and its `xtce_pk_level`, or -1 if it
/// has no value.
pub type xtce_dyn_level_fn = extern "C" fn(
    ctx: *mut c_void,
    pattern: *const c_char,
    len: usize,
    index: *const u32,
    rank: usize,
    level: c_int,
);

/// The value of an algorithm's output, as `xtce_dyn_derived` gives it:
/// what `xtce_pk_output` holds but the output's name, with an
/// enumeration's label given by its bytes.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct xtce_dyn_output {
    /// Whether it has a value.
    pub present: bool,
    /// The double, if `present`: a float's value. Under `--resolve-open
    /// algorithm-output:typed` an integer, enumeration or boolean has the
    /// value of `integer` here too.
    pub value: f64,
    /// What it is: `XTCE_PK_OUTPUT_FLOAT`, `XTCE_PK_OUTPUT_INT`,
    /// `XTCE_PK_OUTPUT_ENUM` or `XTCE_PK_OUTPUT_BOOL`.
    pub form: c_int,
    /// An integer's value, an enumeration's value, or a boolean's 1 or 0,
    /// if `present`.
    pub integer: xtce_i128,
    /// An enumeration's label, `label_len` bytes without a NUL, if
    /// `present`; NULL otherwise.
    pub label: *const c_char,
    /// The bytes of `label`.
    pub label_len: usize,
    /// 0; or, when the double isn't a value of the parameter's type,
    /// `XTCE_PK_OUT_OF_RANGE` for an integer, or `XTCE_PK_INVALID_VALUE`
    /// for an enumeration no label of which lists it; or
    /// `XTCE_PK_CALIBRATION` when the calibrator it goes through under
    /// `--resolve-open algorithm-output-value:raw` gives no value.
    pub error: c_int,
}

impl xtce_dyn_output {
    /// Gives an output to C.
    ///
    /// # Arguments
    ///
    /// * `d` - The output.
    ///
    /// # Returns
    ///
    /// What C is given, its label borrowing the output's.
    fn of(d: Derived<'_>) -> Self {
        let mut o = xtce_dyn_output {
            present: d.present(),
            value: 0.0,
            form: XTCE_PK_OUTPUT_FLOAT,
            integer: xtce_i128::from(0),
            label: std::ptr::null(),
            label_len: 0,
            error: 0,
        };
        let int = |o: &mut Self, form, i: i128| {
            o.form = form;
            o.integer = xtce_i128::from(i);
            o.value = i as f64;
        };
        match d {
            Derived::Float(x) => o.value = x,
            Derived::Int(i) => int(&mut o, XTCE_PK_OUTPUT_INT, i),
            Derived::Enum(v, l) => {
                int(&mut o, XTCE_PK_OUTPUT_ENUM, i128::from(v));
                o.label = l.as_ptr().cast();
                o.label_len = l.len();
            }
            Derived::Bool(b) => int(&mut o, XTCE_PK_OUTPUT_BOOL, i128::from(b)),
            Derived::Failed(e) => o.error = pk::output_error_code(e),
            _ => {}
        }
        o
    }
}

/// Called with each output of an algorithm: its output parameter's XTCE
/// name (not generated code's identifier), `len` bytes without a NUL, and
/// its value, which lasts only for the call.
pub type xtce_dyn_output_fn = extern "C" fn(
    ctx: *mut c_void,
    name: *const c_char,
    len: usize,
    o: *const xtce_dyn_output,
);

/// Called with each field's validity: the field's XTCE name (not generated
/// code's identifier), `len` bytes without a NUL, and 1 if its
/// ValidityCondition holds, 0 if it doesn't, or -1 when the field or a
/// value the condition reads is absent.
pub type xtce_dyn_valid_fn = extern "C" fn(
    ctx: *mut c_void,
    name: *const c_char,
    len: usize,
    valid: c_int,
);

/// Gives an alarm level to C.
///
/// # Arguments
///
/// * `l` - The level, if the field has a value.
///
/// # Returns
///
/// The level, or -1.
fn level(l: Option<AlarmLevel>) -> c_int {
    l.map_or(-1, |l| l as c_int)
}

/// Gives the alarm level of each value of the packet last unpacked into
/// a scratch with an alarm: one for each such value in no array, and one
/// for each element decoded of an array.
///
/// # Arguments
///
/// * `m`       - The mission.
/// * `scratch` - The scratch.
/// * `f`       - Called with each.
/// * `ctx`     - What `f` is given first.
///
/// # Returns
///
/// Success, or a failure's result: a packet error of kind AlarmFailed or
/// AlarmLevel, naming the value and the custom alarm algorithm, when its
/// function gives no level or one above 5, severe, or of kind
/// CriterionFailed, naming the algorithm, when the function of a custom
/// algorithm in an alarm's context or condition, or in a ValidityCondition
/// the alarm reads, can't say whether it holds. `f` is still called for every
/// value: that one with no level (-1), and the others with their levels. When
/// more than one value fails, the result names the first.
#[ffi_export]
pub fn xtce_dyn_alarms(
    m: &xtce_dyn_mission,
    scratch: &xtce_dyn_scratch,
    f: xtce_dyn_level_fn,
    ctx: *mut c_void,
) -> xtce_dyn_result {
    guard(|| {
        let r = m.m.alarms(&scratch.s, |n, ix, l| {
            f(
                ctx,
                n.as_ptr().cast(),
                n.len(),
                ix.as_ptr(),
                ix.len(),
                level(l),
            )
        });
        match r {
            Ok(()) => OK,
            Err(e) => run_error(&m.m, &e, None),
        }
    })
}

/// Gives the alarm level of each value the program has set in a store for
/// a container or meta-command whose type is a parameter type a
/// CommandMetaData defines, as `--resolve-open command-alarm-check:on-set`
/// checks it when it is set (undefined 153), and as `xtce_dyn_alarms`
/// gives a decoded packet's.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `n`   - The container or meta-command.
/// * `s`   - The values set.
/// * `f`   - Called with each.
/// * `ctx` - What `f` is given first.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_UNSUPPORTED` under any other reading of
/// `command-alarm-check`, with a reason naming the reading in force and
/// `on-set`; or another failure's result.
#[ffi_export]
pub fn xtce_dyn_set_alarms(
    m: &xtce_dyn_mission,
    n: xtce_dyn_node,
    s: &xtce_dyn_store,
    f: xtce_dyn_level_fn,
    ctx: *mut c_void,
) -> xtce_dyn_result {
    let Some(n) = node(&m.m, n) else {
        return FOREIGN;
    };
    guard(|| {
        let r = m.m.set_alarms(n, &s.s, |name, ix, l| {
            f(
                ctx,
                name.as_ptr().cast(),
                name.len(),
                ix.as_ptr(),
                ix.len(),
                level(l),
            )
        });
        match r {
            Ok(()) => OK,
            Err(e) => run_error(&m.m, &e, Some(n)),
        }
    })
}

/// Gives whether the ValidityCondition of each field of the packet last
/// unpacked into a scratch holds, for each field whose parameter has one.
///
/// # Arguments
///
/// * `m`       - The mission.
/// * `scratch` - The scratch.
/// * `f`       - Called with each.
/// * `ctx`     - What `f` is given first.
///
/// # Returns
///
/// Success, or a failure's result: a packet error of kind CriterionFailed,
/// naming the algorithm, when the function of a custom algorithm in a field's
/// ValidityCondition, or in the condition of a field it withholds, can't say
/// whether it holds: that field is given -1, and the others are still
/// evaluated and given, the result naming the first.
#[ffi_export]
pub fn xtce_dyn_validity(
    m: &xtce_dyn_mission,
    scratch: &xtce_dyn_scratch,
    f: xtce_dyn_valid_fn,
    ctx: *mut c_void,
) -> xtce_dyn_result {
    guard(|| {
        let r = m.m.validity(&scratch.s, |n, v| {
            let valid = v.map_or(-1, c_int::from);
            f(ctx, n.as_ptr().cast(), n.len(), valid)
        });
        match r {
            Ok(()) => OK,
            Err(e) => run_error(&m.m, &e, None),
        }
    })
}

/// Makes a monitor, the alarm state that change ranges and minimum
/// violations count from one packet to the next.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `out` - Where the monitor goes, to free with `xtce_dyn_monitor_free`;
///           NULL on failure.
///
/// # Returns
///
/// Success, or `XTCE_DYN_STATUS_INTERNAL`.
#[ffi_export]
pub fn xtce_dyn_monitor_new(
    m: &xtce_dyn_mission,
    out: Out<'_, Option<repr_c::Box<xtce_dyn_monitor>>>,
) -> xtce_dyn_result {
    let out = out.write(None);
    guard(move || {
        *out = Some(Box::new(xtce_dyn_monitor { m: m.m.monitor() }).into());
        OK
    })
}

/// Frees a monitor.
///
/// # Arguments
///
/// * `mon` - The monitor, or NULL.
#[ffi_export]
pub fn xtce_dyn_monitor_free(mon: Option<repr_c::Box<xtce_dyn_monitor>>) {
    drop(mon);
}

/// Gives the alarm level of each value with an alarm of the packet last
/// unpacked into a scratch, as `xtce_dyn_alarms` does, counting change
/// ranges and minimum violations in a monitor, which keeps each member's
/// and element's own.
///
/// # Arguments
///
/// * `m`       - The mission.
/// * `scratch` - The scratch.
/// * `mon`     - The monitor.
/// * `t`       - The packet's time, in seconds.
/// * `f`       - Called with each.
/// * `ctx`     - What `f` is given first.
///
/// # Returns
///
/// Success, or a failure's result: a packet error of kind
/// `PercentOfZero`, naming the value, when a change range's change is a
/// percentage of a sample of 0, which can't be judged under the resolve
/// argument "percent-change-baseline-zero:error". `f` is still called
/// for every value: that one with no level, its sample recorded but not
/// counted, and the others with their levels. A custom algorithm that
/// fails, as `xtce_dyn_alarms` says, is such an error too. When more than
/// one value can't be judged, the result names the first.
#[ffi_export]
pub fn xtce_dyn_monitor_alarms(
    m: &xtce_dyn_mission,
    scratch: &xtce_dyn_scratch,
    mon: &mut xtce_dyn_monitor,
    t: f64,
    f: xtce_dyn_level_fn,
    ctx: *mut c_void,
) -> xtce_dyn_result {
    guard(|| {
        let r = m.m.monitor_alarms(&scratch.s, &mut mon.m, t, |n, ix, l| {
            f(
                ctx,
                n.as_ptr().cast(),
                n.len(),
                ix.as_ptr(),
                ix.len(),
                level(l),
            )
        });
        match r {
            Ok(()) => OK,
            Err(e) => run_error(&m.m, &e, None),
        }
    })
}

/// Gives each output of the MathAlgorithms and CustomAlgorithms of the
/// packet last unpacked into a scratch: a CustomAlgorithm's from the
/// function `xtce_dyn_set_outputs` set, none if none is set.
///
/// # Arguments
///
/// * `m`       - The mission.
/// * `scratch` - The scratch.
/// * `f`       - Called with each.
/// * `ctx`     - What `f` is given first.
///
/// # Returns
///
/// Success, or a failure's result: a packet error of kind CriterionFailed,
/// naming the algorithm, when, under the resolve argument "validity-
/// effect:withhold", the function of a custom algorithm in the
/// ValidityCondition of a value an algorithm reads can't say whether it
/// holds: that output is given as absent, and the others are still given, the
/// result naming the first.
#[ffi_export]
pub fn xtce_dyn_derived(
    m: &xtce_dyn_mission,
    scratch: &xtce_dyn_scratch,
    f: xtce_dyn_output_fn,
    ctx: *mut c_void,
) -> xtce_dyn_result {
    guard(|| {
        let r = m.m.derived(&scratch.s, |n, v| {
            let (p, l) = (n.as_ptr().cast(), n.len());
            f(ctx, p, l, &xtce_dyn_output::of(v))
        });
        match r {
            Ok(()) => OK,
            Err(e) => run_error(&m.m, &e, None),
        }
    })
}

// --- streams -----------------------------------------------------------

/// Gives how many streams the mission has.
///
/// # Arguments
///
/// * `m` - The mission.
///
/// # Returns
///
/// The count.
#[ffi_export]
pub fn xtce_dyn_stream_count(m: &xtce_dyn_mission) -> usize {
    m.m.streams().len()
}

/// Writes one stream's qualified name.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `i`   - Its place in the list.
/// * `buf` - Where the name goes.
///
/// # Returns
///
/// The bytes the name takes, without its NUL; 0 past the end.
#[ffi_export]
pub fn xtce_dyn_stream_name(
    m: &xtce_dyn_mission,
    i: usize,
    buf: c_slice::Mut<'_, u8>,
) -> usize {
    let names = m.m.streams();
    put(buf, names.get(i).map_or("", |n| n.as_str()).as_bytes())
}

/// Makes a stream's frame synchronizer, which keeps the mission alive
/// until it is freed; the functions of the stream's algorithms must be
/// set first.
///
/// # Arguments
///
/// * `m`       - The mission.
/// * `path`    - The stream's qualified name.
/// * `out`     - Where the stream goes, to free with `xtce_dyn_deframer_free`;
///               NULL on failure.
/// * `why`     - Where the whole message goes on failure, naming the path and
///               the places tried.
/// * `why_len` - Where the bytes the message takes go, or NULL.
///
/// # Returns
///
/// Success, `XTCE_DYN_STATUS_LOOKUP` or `XTCE_DYN_STATUS_ARGUMENT`.
#[ffi_export]
pub fn xtce_dyn_stream(
    m: &xtce_dyn_mission,
    path: Option<char_p::Ref<'_>>,
    out: Out<'_, Option<repr_c::Box<xtce_dyn_deframer>>>,
    why: c_slice::Mut<'_, u8>,
    why_len: Option<&mut usize>,
) -> xtce_dyn_result {
    guard(move || {
        let made = match text(path) {
            None => Err(Missed::Code(fail(
                XTCE_DYN_STATUS_ARGUMENT,
                XTCE_DYN_ERROR_BAD_PATH,
            ))),
            Some(p) => m.m.owned_stream(p).map_err(Missed::Look),
        };
        match made {
            Ok(d) => {
                out.write(Some(Box::new(xtce_dyn_deframer { d }).into()));
                tell_bytes(Told::new(why, why_len), b"");
                OK
            }
            Err(e) => {
                out.write(None);
                missed(&m.m, e, Told::new(why, why_len))
            }
        }
    })
}

/// Frees a stream's frame synchronizer.
///
/// # Arguments
///
/// * `d` - The stream, or NULL.
#[ffi_export]
pub fn xtce_dyn_deframer_free(d: Option<repr_c::Box<xtce_dyn_deframer>>) {
    drop(d);
}

/// Called with each frame a stream completes, `len` bytes.
pub type xtce_dyn_frame_fn =
    extern "C" fn(ctx: *mut c_void, frame: *const u8, len: usize);

/// The message of an error of a stream, written as it is shown.
struct StreamMessage<'a> {
    /// The stream.
    d: &'a xtce_dyn_deframer,
    /// The error.
    e: StreamError,
}

impl fmt::Display for StreamMessage<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.d.d.write_error(&self.e, Spelling::C, f)
    }
}

/// Takes a stream's next bytes, calling a function with each frame they
/// complete.  It allocates nothing.
///
/// # Arguments
///
/// * `d`       - The stream.
/// * `data`    - The bytes, in the order they arrive.
/// * `f`       - Called with each frame.
/// * `ctx`     - What `f` is given first.
/// * `why`     - Where the whole message goes on failure, naming the
///               stream and its InvertAlgorithm or the state.
/// * `why_len` - Where the bytes the message takes go, or NULL.
///
/// # Returns
///
/// Success, or `XTCE_DYN_STATUS_PACKET` with `XTCE_DYN_ERROR_INVERT`
/// when the InvertAlgorithm of the stream, or of one its input comes
/// from, gives no answer, or one that is neither 0 nor 1, or with
/// `XTCE_DYN_ERROR_DECODE` when the DecodingAlgorithm of such a
/// CustomStream returns false, or with
/// `XTCE_DYN_ERROR_FRAME_OUTSIDE_LOCK` when, under `--resolve-open
/// frames-given:reject`, the bytes complete a frame of one of them whose
/// pattern was found outside Lock, or with
/// `XTCE_DYN_ERROR_FRAME_TOO_LONG` when, under `--resolve-open
/// frame-too-long:reject`, they complete a frame of one of them longer
/// than the largest container it holds; any of these stops it: the rest
/// of the bytes are not taken.
#[ffi_export]
pub fn xtce_dyn_deframer_push(
    d: &mut xtce_dyn_deframer,
    data: c_slice::Ref<'_, u8>,
    f: xtce_dyn_frame_fn,
    ctx: *mut c_void,
    why: c_slice::Mut<'_, u8>,
    why_len: Option<&mut usize>,
) -> xtce_dyn_result {
    let got =
        d.d.push(data.as_slice(), |fr| f(ctx, fr.as_ptr(), fr.len()));
    let told = Told::new(why, why_len);
    match got {
        Ok(()) => {
            tell_bytes(told, b"");
            OK
        }
        Err(e) => {
            tell(told, &StreamMessage { d, e });
            let (n, answer) = e.why.numbers();
            let (packet, error) = match e.why {
                StreamFault::Sync(SyncError::Failed { .. }) => {
                    (pk::XTCE_PK_INVERT_FAILED, XTCE_DYN_ERROR_INVERT)
                }
                StreamFault::Sync(SyncError::NotABit { .. }) => {
                    (pk::XTCE_PK_INVERT_ANSWER, XTCE_DYN_ERROR_INVERT)
                }
                StreamFault::Sync(SyncError::OutsideLock { .. }) => (
                    pk::XTCE_PK_FRAME_OUTSIDE_LOCK,
                    XTCE_DYN_ERROR_FRAME_OUTSIDE_LOCK,
                ),
                StreamFault::Sync(SyncError::TooLong { .. }) => {
                    (pk::XTCE_PK_FRAME_TOO_LONG, XTCE_DYN_ERROR_FRAME_TOO_LONG)
                }
                StreamFault::Decode => {
                    (pk::XTCE_PK_DECODE_FAILED, XTCE_DYN_ERROR_DECODE)
                }
                // SyncError and StreamFault are non_exhaustive, for crates
                // that may be built with a later tcsxtce, but this bridge
                // is built only with the tcsxtce and tcsxtce-parse of its
                // own workspace, whose every kind is matched above.
                _ => unreachable!("a stream fault this bridge doesn't know"),
            };
            xtce_dyn_result {
                packet,
                at: e.depth,
                n,
                got_i: i64::try_from(answer).unwrap_or(i64::MAX),
                ..fail(XTCE_DYN_STATUS_PACKET, error)
            }
        }
    }
}

/// Gives where the synchronizer of a stream, or of one its input comes
/// from, stands: its state, how far Verify or Check has got, whether
/// AutoInvert has inverted the stream, and how many times it has entered
/// each state.  It allocates nothing.
///
/// # Arguments
///
/// * `d`     - The stream.
/// * `depth` - Which stream: 0 for this one, 1 for the one its input comes
///             from, 2 for that one's, and so on.
/// * `out`   - Where the status goes; left alone when there is none.
///
/// # Returns
///
/// Whether there is a status: false where there is no stream that deep,
/// or it has no sync states (a VariableFrameStream or a CustomStream).
#[ffi_export]
pub fn xtce_dyn_deframer_status(
    d: &xtce_dyn_deframer,
    depth: usize,
    out: &mut xtce_pk_sync_status,
) -> bool {
    match d.d.sync_status(depth) {
        Some(s) => {
            *out = s.into();
            true
        }
        None => false,
    }
}

/// Gives the container each frame of a stream is.
///
/// # Arguments
///
/// * `m`       - The mission.
/// * `path`    - The stream's qualified name.
/// * `out`     - Where the container goes, or NULL.
/// * `is`      - Where whether its frames are a container's goes, rather than a
///               CustomStream's, or NULL.
/// * `why`     - Where the whole message goes on failure, naming the path and
///               the places tried.
/// * `why_len` - Where the bytes the message takes go, or NULL.
///
/// # Returns
///
/// Success, `XTCE_DYN_STATUS_LOOKUP` or `XTCE_DYN_STATUS_ARGUMENT`.
#[ffi_export]
pub fn xtce_dyn_stream_container(
    m: &xtce_dyn_mission,
    path: Option<char_p::Ref<'_>>,
    out: Option<&mut xtce_dyn_node>,
    is: Option<&mut bool>,
    why: c_slice::Mut<'_, u8>,
    why_len: Option<&mut usize>,
) -> xtce_dyn_result {
    guard(|| {
        let found = match text(path) {
            None => Err(Missed::Code(fail(
                XTCE_DYN_STATUS_ARGUMENT,
                XTCE_DYN_ERROR_BAD_PATH,
            ))),
            Some(p) => m.m.stream_container(p).map_err(Missed::Look),
        };
        let n = match found {
            Ok(n) => n,
            Err(e) => return missed(&m.m, e, Told::new(why, why_len)),
        };
        tell_bytes(Told::new(why, why_len), b"");
        if let (Some(out), Some(n)) = (out, n) {
            *out = c_node(n);
        }
        if let Some(is) = is {
            *is = n.is_some();
        }
        OK
    })
}

// --- lone values -------------------------------------------------------

/// Looks a parameter type up from a base.
///
/// # Arguments
///
/// * `m`       - The mission.
/// * `base`    - The SpaceSystem the path is relative to.
/// * `path`    - The type's path, NUL-terminated.
/// * `out`     - Where the type goes.
/// * `why`     - Where the whole message goes on failure, naming the path and
///               the places tried.
/// * `why_len` - Where the bytes the message takes go, or NULL.
///
/// # Returns
///
/// Success, or `XTCE_DYN_STATUS_LOOKUP`.
#[ffi_export]
pub fn xtce_dyn_parameter_type(
    m: &xtce_dyn_mission,
    base: xtce_dyn_space,
    path: Option<char_p::Ref<'_>>,
    out: Option<&mut xtce_dyn_type>,
    why: c_slice::Mut<'_, u8>,
    why_len: Option<&mut usize>,
) -> xtce_dyn_result {
    lookup(&m.m, out, Told::new(why, why_len), || {
        let b = space(&m.m, base).ok_or(LOOK_FOREIGN)?;
        let p = text(path).ok_or(LOOK_BAD_PATH)?;
        let t = m.m.parameter_type(b, p).map_err(Missed::Look)?;
        Ok(c_type(&t))
    })
}

/// Looks an argument type up from a base, as `xtce_dyn_parameter_type` looks
/// a parameter type up.
///
/// # Arguments
///
/// * `m`       - The mission.
/// * `base`    - The SpaceSystem the path is relative to.
/// * `path`    - The type's path, NUL-terminated.
/// * `out`     - Where the type goes.
/// * `why`     - Where the whole message goes on failure, naming the path and
///               the places tried.
/// * `why_len` - Where the bytes the message takes go, or NULL.
///
/// # Returns
///
/// Success, or `XTCE_DYN_STATUS_LOOKUP`.
#[ffi_export]
pub fn xtce_dyn_argument_type(
    m: &xtce_dyn_mission,
    base: xtce_dyn_space,
    path: Option<char_p::Ref<'_>>,
    out: Option<&mut xtce_dyn_type>,
    why: c_slice::Mut<'_, u8>,
    why_len: Option<&mut usize>,
) -> xtce_dyn_result {
    lookup(&m.m, out, Told::new(why, why_len), || {
        let b = space(&m.m, base).ok_or(LOOK_FOREIGN)?;
        let p = text(path).ok_or(LOOK_BAD_PATH)?;
        let t = m.m.argument_type(b, p).map_err(Missed::Look)?;
        Ok(c_type(&t))
    })
}

/// Gives how many scalars a value of a type has.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `h` - The type.
/// * `n` - Where the count goes.
///
/// # Returns
///
/// Whether the count is fixed and `n` isn't NULL.
#[ffi_export]
pub fn xtce_dyn_value_count(
    m: &xtce_dyn_mission,
    h: xtce_dyn_type,
    n: Option<&mut usize>,
) -> bool {
    match (ty(&m.m, h).and_then(|t| m.m.value_count(&t)), n) {
        (Some(c), Some(n)) => {
            *n = c;
            true
        }
        _ => false,
    }
}

/// Gives one scalar of a value of a type: its path within the value, and
/// its type.
///
/// # Arguments
///
/// * `m`        - The mission.
/// * `h`        - The type.
/// * `i`        - The scalar's place.
/// * `ty_out`   - Where its type goes, or NULL.
/// * `buf`      - Where its path goes.
/// * `path_len` - Where the bytes its path takes go, or NULL.
///
/// # Returns
///
/// Success, or `XTCE_DYN_STATUS_ARGUMENT` if there is no such scalar.
#[ffi_export]
pub fn xtce_dyn_value_type(
    m: &xtce_dyn_mission,
    h: xtce_dyn_type,
    i: usize,
    ty_out: Option<&mut xtce_dyn_type>,
    buf: c_slice::Mut<'_, u8>,
    path_len: Option<&mut usize>,
) -> xtce_dyn_result {
    guard(|| {
        let all = ty(&m.m, h).and_then(|t| m.m.value_types(&t));
        let Some((path, t)) = all.as_ref().and_then(|a| a.get(i)) else {
            return fail(XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_ERROR_NO_SCALAR);
        };
        if let Some(o) = ty_out {
            *o = c_type(t);
        }
        let n = put(buf, path.as_bytes());
        if let Some(l) = path_len {
            *l = n;
        }
        OK
    })
}

/// Gives the most bytes a value of a type takes.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `h` - The type.
/// * `n` - Where the bytes go.
///
/// # Returns
///
/// Whether there is a bound and `n` isn't NULL.
#[ffi_export]
pub fn xtce_dyn_max_encoded_bytes(
    m: &xtce_dyn_mission,
    h: xtce_dyn_type,
    n: Option<&mut usize>,
) -> bool {
    match (ty(&m.m, h).and_then(|t| m.m.max_encoded_bytes(&t)), n) {
        (Some(b), Some(n)) => {
            *n = b;
            true
        }
        _ => false,
    }
}

/// Makes storage for encoding and decoding values of a type.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `h`   - The type.
/// * `out` - Where the storage goes, to free with
///           `xtce_dyn_value_space_free`; NULL on failure.
///
/// # Returns
///
/// Success, or `XTCE_DYN_STATUS_ARGUMENT` for a handle that isn't the
/// mission's.
#[ffi_export]
pub fn xtce_dyn_value_space_new(
    m: &xtce_dyn_mission,
    h: xtce_dyn_type,
    out: Out<'_, Option<repr_c::Box<xtce_dyn_value_space>>>,
) -> xtce_dyn_result {
    let out = out.write(None);
    guard(move || {
        let Some(s) = value_space(&m.m, h) else {
            return FOREIGN;
        };
        *out = Some(Box::new(s).into());
        OK
    })
}

/// Makes storage for encoding and decoding values of a type.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `h` - The type.
///
/// # Returns
///
/// The storage, or `None` for a handle that isn't the mission's.
fn value_space(m: &Mission, h: xtce_dyn_type) -> Option<xtce_dyn_value_space> {
    let t = ty(m, h)?;
    // Each scalar's room, at its place.
    let rooms: Vec<usize> = m
        .value_types(&t)
        .unwrap_or_default()
        .iter()
        .map(|(_, s)| int_room(s.model()))
        .collect();
    let at: Box<[usize]> = std::iter::once(0)
        .chain(rooms.iter().scan(0, |end, r| {
            *end += r;
            Some(*end)
        }))
        .collect();
    let wides = rooms.iter().filter(|r| **r > 0).count();
    Some(xtce_dyn_value_space {
        s: m.value_space(&t),
        wide: vec![0; at[at.len() - 1]].into_boxed_slice(),
        at,
        big: vec![WideInt::default(); wides].into_boxed_slice(),
    })
}

/// Frees storage for values.
///
/// # Arguments
///
/// * `s` - The storage, or NULL.
#[ffi_export]
pub fn xtce_dyn_value_space_free(s: Option<repr_c::Box<xtce_dyn_value_space>>) {
    drop(s);
}

/// Encodes a value of a type from its scalars.
///
/// # Arguments
///
/// * `m`       - The mission.
/// * `h`       - The type.
/// * `s`       - Storage made for the type.
/// * `values`  - The scalars, in the order `xtce_dyn_value_type` lists
///               them.
/// * `out`     - Where the bytes go.
/// * `written` - Where the bytes written go.
///
/// # Returns
///
/// Success, `XTCE_DYN_STATUS_SET` if the scalars don't encode or don't
/// fit,
/// or `XTCE_DYN_STATUS_ARGUMENT`.
#[ffi_export]
pub fn xtce_dyn_encode(
    m: &xtce_dyn_mission,
    h: xtce_dyn_type,
    s: &mut xtce_dyn_value_space,
    values: c_slice::Ref<'_, xtce_dyn_datum<'_>>,
    out: c_slice::Mut<'_, u8>,
    written: Option<&mut usize>,
) -> xtce_dyn_result {
    guard(|| {
        let Some(written) = written else {
            return NULL;
        };
        let Some(t) = ty(&m.m, h) else {
            return FOREIGN;
        };
        let vs = values.as_slice();
        let xtce_dyn_value_space { s: space, big, .. } = s;
        // An integer of more than 16 bytes is made a `WideInt` first, in
        // the room for it, the scalars' in order.
        let long = |d: &xtce_dyn_datum<'_>| {
            d.kind == XTCE_DYN_KIND_BIG && d.bytes.len() > 16
        };
        let mut room = big.iter_mut();
        for d in vs.iter().filter(|d| long(d)) {
            let w = room.next().and_then(|w| {
                *w = from_le_bytes(d.bytes.as_slice())?;
                Some(())
            });
            if w.is_none() {
                return set_error(XTCE_DYN_STATUS_SET, &SetError::OutOfRange);
            }
        }
        // encode_from asks for each scalar once, in order.
        let mut room = big.iter();
        let r = m.m.encode_from(
            &t,
            vs.len(),
            &mut |i| match room.next().filter(|_| long(&vs[i])) {
                Some(w) => Ok(Datum::Big(w)),
                None => rust_datum(&vs[i]),
            },
            space,
            out.as_slice(),
        );
        match r {
            Ok(n) => {
                *written = n;
                OK
            }
            Err(SetError::Foreign) => {
                fail(XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_ERROR_OTHER_TYPE)
            }
            Err(e) => set_error(XTCE_DYN_STATUS_SET, &e),
        }
    })
}

/// Decodes a value of a type into its scalars.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `h`    - The type.
/// * `s`    - Storage made for the type; the strings, binary values and
///            wide integers decoded are its, valid until it is next used.
/// * `data` - The bytes, the value first.
/// * `out`  - Where the scalars go, as many as the type has, in the order
///            `xtce_dyn_value_type` lists them; what they held isn't
///            read.
/// * `used` - Where the bytes the value took go.
///
/// # Returns
///
/// Success, `XTCE_DYN_STATUS_PACKET` if the bytes don't decode or `out`
/// has room for another number of scalars, or `XTCE_DYN_STATUS_ARGUMENT`.
#[ffi_export]
pub fn xtce_dyn_decode<'a>(
    m: &xtce_dyn_mission,
    h: xtce_dyn_type,
    s: &'a mut xtce_dyn_value_space,
    data: c_slice::Ref<'_, u8>,
    out: c_slice::Mut<'_, xtce_dyn_datum<'a>>,
    used: Option<&mut usize>,
) -> xtce_dyn_result {
    guard(move || {
        let Some(used) = used else {
            return NULL;
        };
        let Some(t) = ty(&m.m, h) else {
            return FOREIGN;
        };
        let dst = out.as_slice();
        let count = dst.len();
        let xtce_dyn_value_space {
            s: space, wide, at, ..
        } = s;
        // Each scalar's room for a wide integer, taken in order.
        let mut rest: &'a mut [u8] = wide;
        let mut from = 0;
        let mut bad = false;
        let r = m.m.decode_each(&t, data.as_slice(), space, &mut |i, d, _| {
            let w = at.get(i..i + 2).and_then(|r| {
                let skip = std::mem::take(&mut rest).get_mut(r[0] - from..)?;
                let (w, after) = skip.split_at_mut(r[1] - r[0]);
                (rest, from) = (after, r[1]);
                Some(w)
            });
            match (dst.get_mut(i), w) {
                (Some(o), Some(w)) => match c_datum(d, w) {
                    Some(c) => *o = c,
                    None => bad = true,
                },
                _ => bad = true,
            }
        });
        match r {
            Ok((_, n)) if bad || n != count => {
                fail(XTCE_DYN_STATUS_PACKET, XTCE_DYN_ERROR_SCALARS)
            }
            Ok((u, _)) => {
                *used = u;
                OK
            }
            Err(RunError::Foreign) => {
                fail(XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_ERROR_OTHER_TYPE)
            }
            Err(e) => run_error(&m.m, &e, None),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tcsxtce::packet::OutputError;

    #[test]
    fn outputs_reach_c_in_their_forms() {
        // Undefined 48, under --resolve-open algorithm-output:typed.
        let o = xtce_dyn_output::of(Derived::Float(2.5));
        assert_eq!(
            (o.present, o.form, o.value),
            (true, XTCE_PK_OUTPUT_FLOAT, 2.5)
        );
        let o = xtce_dyn_output::of(Derived::Int(-3));
        assert_eq!((o.form, i128::from(o.integer)), (XTCE_PK_OUTPUT_INT, -3));
        let on = "ON";
        let o = xtce_dyn_output::of(Derived::Enum(1, on));
        assert_eq!((o.form, i128::from(o.integer)), (XTCE_PK_OUTPUT_ENUM, 1));
        // The label borrows the output's.
        assert_eq!((o.label.cast::<u8>(), o.label_len), (on.as_ptr(), 2));
        let o = xtce_dyn_output::of(Derived::Bool(true));
        assert_eq!((o.form, i128::from(o.integer)), (XTCE_PK_OUTPUT_BOOL, 1));
        let o = xtce_dyn_output::of(Derived::Failed(OutputError::OutOfRange));
        assert_eq!((o.present, o.error), (false, pk::XTCE_PK_OUT_OF_RANGE));
        let o = xtce_dyn_output::of(Derived::Failed(OutputError::InvalidValue));
        assert_eq!((o.present, o.error), (false, pk::XTCE_PK_INVALID_VALUE));
        let o = xtce_dyn_output::of(Derived::Failed(OutputError::Calibration));
        assert_eq!((o.present, o.error), (false, pk::XTCE_PK_CALIBRATION));
        let o = xtce_dyn_output::of(Derived::Failed(OutputError::Undefined));
        assert_eq!((o.present, o.error), (false, pk::XTCE_PK_UNDEFINED));
        let o = xtce_dyn_output::of(Derived::Absent);
        assert_eq!((o.present, o.error), (false, 0));
    }

    #[test]
    fn a_parameter_held_twice_is_described_without_a_mission_too() {
        // Without the mission the slot's name can't be given; the reason
        // and the readings that relax it still are.
        let r = xtce_dyn_result {
            mission: 1,
            at: 0,
            ..fail(XTCE_DYN_STATUS_SET, XTCE_DYN_ERROR_SET_HELD_TWICE)
        };
        let mut text = String::new();
        describe(&r, None, None, &mut text).unwrap();
        assert_eq!(text, SetError::HELD_TWICE);
    }

    #[test]
    fn range_codes_follow_the_kinds_of_limit() {
        // Each XTCE_DYN_RANGE_ code is its kind's place in RangeOf::ALL,
        // and a result carries the kind there and back.
        let codes = [
            (XTCE_DYN_RANGE_UNSIGNED_TYPE, RangeOf::UnsignedType),
            (XTCE_DYN_RANGE_SIGNED_TYPE, RangeOf::SignedType),
            (XTCE_DYN_RANGE_UNSIGNED, RangeOf::Unsigned),
            (XTCE_DYN_RANGE_TWOS_COMPLEMENT, RangeOf::TwosComplement),
            (XTCE_DYN_RANGE_SIGN_MAGNITUDE, RangeOf::SignMagnitude),
            (XTCE_DYN_RANGE_ONES_COMPLEMENT, RangeOf::OnesComplement),
            (XTCE_DYN_RANGE_BCD, RangeOf::Bcd),
            (XTCE_DYN_RANGE_PACKED_BCD, RangeOf::PackedBcd),
        ];
        assert_eq!(codes.len(), RangeOf::ALL.len());
        for (code, of) in codes {
            let e = SetError::Range {
                given: tcsxtce_parse::dynxtce::from_i128(-1),
                bits: 8,
                of,
            };
            let r = set_error(XTCE_DYN_STATUS_SET, &e);
            assert_eq!(r.packet, code, "{of:?}");
            assert_eq!(set_error_of(&r), Some(e));
        }
    }
}
