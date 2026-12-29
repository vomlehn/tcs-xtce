//! The current value table (CVT) for C: the `xtce_dyn_cvt_` functions and
//! the `_with` functions that decode and encode reading one, over
//! [`tcsxtce_parse::dynxtce::Cvt`] (`docs/cvt-design.rst`).
//!
//! Each function takes the table's lock for the call alone and gives it
//! back before returning: an entry is copied out, a string's, binary
//! value's or wide integer's bytes into a buffer the caller gives, so
//! that nothing the caller holds borrows from the table. Two entries read
//! by two calls may therefore be of two states of the table; a reader
//! that must know compares their sequences. A table may be used from any
//! number of threads at once.

use std::sync::Arc;

use safer_ffi::prelude::*;
use tcsxtce_parse::dynxtce::{
    Cvt, CvtError, CvtLook, Datum, Entry, Measured, Mission, Origin, RawValue,
    SaveFormatError, State, Time, Validity, WIDE_BYTES,
};
use tcsxtce_parse::resolve::ISSUES;
use tcsxtce_parse::setting::Spelling;

use super::{
    c_datum, c_node, datum, fail, given_value, node, number, run_error,
    set_error, slot, tell, xtce_dyn_datum, xtce_dyn_measured, xtce_dyn_mission,
    xtce_dyn_node, xtce_dyn_raw_state, xtce_dyn_result, xtce_dyn_scratch,
    xtce_dyn_slot, xtce_dyn_store, Told, FOREIGN, NULL, OK,
    XTCE_DYN_ERROR_NO_ROOM, XTCE_DYN_ERROR_UNKNOWN, XTCE_DYN_KIND_INT,
    XTCE_DYN_MEASURED_LENGTH, XTCE_DYN_MEASURED_NEED, XTCE_DYN_MEASURED_NOT,
    XTCE_DYN_RAW_NOT_YET_ENCODED, XTCE_DYN_RAW_UNSET, XTCE_DYN_RAW_VALUE,
    XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_STATUS_INTERNAL, XTCE_DYN_STATUS_SET,
    XTCE_DYN_STATUS_TABLE,
};

/// The packet holds no packet decoded whole, so there is nothing to
/// commit.
pub const XTCE_DYN_ERROR_CVT_NO_PACKET: i32 = 73;
/// A setter may not give a value of the origin `n`, an
/// `XTCE_DYN_ORIGIN_` code, to the slot `at`.
pub const XTCE_DYN_ERROR_CVT_ORIGIN: i32 = 74;
/// The slot `at` is of a parameter marked `readOnly`, which only its data
/// source may set.
pub const XTCE_DYN_ERROR_CVT_READ_ONLY: i32 = 75;
/// The packet of the node `node` holds the parameter of the slot `at`
/// more than once under `--resolve-open instance-zero:reject`, which
/// refuses it (`n` is 0), or one a condition reads from the table in an
/// entry of its own, whose recording is not yet supported (`n` is 1).
pub const XTCE_DYN_ERROR_CVT_HELD_TWICE: i32 = 76;
/// The table keeps fewer than `n` values of the slot `at` before its
/// latest.
pub const XTCE_DYN_ERROR_CVT_NOT_KEPT: i32 = 77;
/// The buffer given for a save is shorter than the `n` bytes it takes.
pub const XTCE_DYN_ERROR_CVT_TOO_SMALL: i32 = 78;
/// The save is of version `n` of the format; this library reads version
/// `got_i`.
pub const XTCE_DYN_ERROR_CVT_VERSION: i32 = 79;
/// The save is of a table of another mission: its digest isn't the
/// mission's. The `why` of `xtce_dyn_cvt_restored` names both digests.
pub const XTCE_DYN_ERROR_CVT_DIGEST: i32 = 80;
/// The bytes aren't a save: at byte `n`, what `packet`, an
/// `XTCE_DYN_SAVE_` code, says.
pub const XTCE_DYN_ERROR_CVT_FORMAT: i32 = 81;
/// A thread panicked while it was writing to the table, which can't be
/// used again.
pub const XTCE_DYN_ERROR_CVT_POISONED: i32 = 82;
/// The buffer given for an entry's bytes is shorter than the `n` bytes
/// its value and raw value take.
pub const XTCE_DYN_ERROR_CVT_ENTRY_ROOM: i32 = 83;
/// The save is of a table of the mission read with other
/// `--resolve-open` readings: `n` is the place of the first point whose
/// reading differs, from 0, in the list of points `--resolve-open` takes,
/// which is alphabetical. The `why` of `xtce_dyn_cvt_restored` names the
/// point and both readings.
pub const XTCE_DYN_ERROR_CVT_READINGS: i32 = 84;

/// The bytes don't start with a save's mark.
pub const XTCE_DYN_SAVE_MARK: i32 = 0;
/// The bytes end in the middle of an entry.
pub const XTCE_DYN_SAVE_SHORT: i32 = 1;
/// A slot's number the mission doesn't have.
pub const XTCE_DYN_SAVE_SLOT: i32 = 2;
/// A slot of a parameter whose `persistence` is false.
pub const XTCE_DYN_SAVE_NOT_PERSISTENT: i32 = 3;
/// A slot given a second time.
pub const XTCE_DYN_SAVE_TWICE: i32 = 4;
/// A byte saying what follows that the format doesn't define.
pub const XTCE_DYN_SAVE_TAG: i32 = 5;
/// A string's bytes that aren't UTF-8.
pub const XTCE_DYN_SAVE_TEXT: i32 = 6;
/// Bytes after the last entry the save counts.
pub const XTCE_DYN_SAVE_TRAILING: i32 = 7;
/// A `--resolve-open` point or reading this library doesn't have, or a
/// point given a second time: a save another tcs-xtce made.
pub const XTCE_DYN_SAVE_POINT: i32 = 8;

/// Nothing has given the slot a value, and it has no initialValue.
pub const XTCE_DYN_STATE_UNSET: i32 = 0;
/// The slot holds its initialValue, nothing having recorded a value.
pub const XTCE_DYN_STATE_INITIAL: i32 = 1;
/// A packet or a setter recorded the value.
pub const XTCE_DYN_STATE_RECORDED: i32 = 2;

/// Nothing recorded the value: the slot is unset or holds its
/// initialValue.
pub const XTCE_DYN_ORIGIN_NONE: i32 = 0;
/// A packet, committed with `xtce_dyn_cvt_commit`, of the entry's
/// `node`.
pub const XTCE_DYN_ORIGIN_PACKET: i32 = 1;
/// The program, speaking for the parameter's data source: the one origin
/// that may set a `readOnly` parameter.
pub const XTCE_DYN_ORIGIN_DATA_SOURCE: i32 = 2;
/// An operator's setting, made through the program.
pub const XTCE_DYN_ORIGIN_OPERATOR: i32 = 3;
/// A save of an earlier table, restored with `xtce_dyn_cvt_restored`.
pub const XTCE_DYN_ORIGIN_RESTORE: i32 = 4;

/// The parameter has no ValidityCondition, or it wasn't evaluated for the
/// value.
pub const XTCE_DYN_VALIDITY_UNJUDGED: i32 = 0;
/// The ValidityCondition held.
pub const XTCE_DYN_VALIDITY_VALID: i32 = 1;
/// The ValidityCondition didn't hold.
pub const XTCE_DYN_VALIDITY_INVALID: i32 = 2;

/// A current value table: the latest value of every slot of a mission,
/// with what recorded it and when. Any number of threads may use it at
/// once.
#[derive_ReprC]
#[repr(opaque)]
pub struct xtce_dyn_cvt {
    /// The table.
    t: Cvt,
    /// Its mission, which names its slots in messages and checks the
    /// handles given.
    m: Arc<Mission>,
}

/// One slot's entry, copied out of a table: its value, raw value and
/// record. Its bytes are in the buffer the caller gave.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct xtce_dyn_table_entry<'a> {
    /// Whether the slot holds a value, and of which kind: an
    /// `XTCE_DYN_STATE_` code.
    pub state: i32,
    /// The engineering (calibrated) value; an integer 0 while the state
    /// is `XTCE_DYN_STATE_UNSET`.
    pub value: xtce_dyn_datum<'a>,
    /// Whether the slot has a raw value: an `XTCE_DYN_RAW_` code.
    pub raw_state: xtce_dyn_raw_state,
    /// The raw value, where `raw_state` is `XTCE_DYN_RAW_VALUE`; an
    /// integer 0 otherwise.
    pub raw: xtce_dyn_datum<'a>,
    /// What recorded the value: an `XTCE_DYN_ORIGIN_` code.
    pub origin: i32,
    /// For `XTCE_DYN_ORIGIN_PACKET`, the packet's container or
    /// meta-command; no node of any mission (mission 0) otherwise.
    pub node: xtce_dyn_node,
    /// The time the value was recorded with, in the nanoseconds from an
    /// epoch the program chose that it gave; 0 unless the state is
    /// `XTCE_DYN_STATE_RECORDED`.
    pub time: i64,
    /// What the value's ValidityCondition gave: an `XTCE_DYN_VALIDITY_`
    /// code.
    pub validity: i32,
    /// How many values the slot has recorded: 0 while it is unset or
    /// holds its initialValue, one more with each value recorded.
    pub sequence: u64,
    /// The bytes the value and the raw value take in the buffer, together:
    /// more than the buffer holds where the call failed with
    /// `XTCE_DYN_ERROR_CVT_ENTRY_ROOM`.
    pub need: usize,
}

/// Says whether an error code is one of a current value table's.
///
/// # Arguments
///
/// * `e` - The `XTCE_DYN_ERROR_` code.
///
/// # Returns
///
/// Whether it is.
pub(super) fn is_cvt_error(e: i32) -> bool {
    (XTCE_DYN_ERROR_CVT_NO_PACKET..=XTCE_DYN_ERROR_CVT_READINGS).contains(&e)
}

/// Each kind of save format error, in the order of the `XTCE_DYN_SAVE_`
/// codes.
const SAVE_ERRORS: [SaveFormatError; 9] = [
    SaveFormatError::Mark,
    SaveFormatError::Short,
    SaveFormatError::Slot,
    SaveFormatError::NotPersistent,
    SaveFormatError::Twice,
    SaveFormatError::Tag,
    SaveFormatError::Text,
    SaveFormatError::Trailing,
    SaveFormatError::Point,
];

/// Gives the `XTCE_DYN_ORIGIN_` code of an origin.
///
/// # Arguments
///
/// * `o` - The origin, or `None`.
///
/// # Returns
///
/// The code, and the packet's node for a packet's origin.
fn origin_code(o: Option<Origin>) -> (i32, xtce_dyn_node) {
    let none = xtce_dyn_node {
        mission: 0,
        index: usize::MAX,
    };
    match o {
        Some(Origin::Packet(n)) => (XTCE_DYN_ORIGIN_PACKET, c_node(n)),
        Some(Origin::DataSource) => (XTCE_DYN_ORIGIN_DATA_SOURCE, none),
        Some(Origin::Operator) => (XTCE_DYN_ORIGIN_OPERATOR, none),
        Some(Origin::Restore) => (XTCE_DYN_ORIGIN_RESTORE, none),
        // None, or an origin newer than this interface.
        _ => (XTCE_DYN_ORIGIN_NONE, none),
    }
}

/// Gives the origin a setter's `XTCE_DYN_ORIGIN_` code names.
///
/// # Arguments
///
/// * `m`    - The mission, for a packet's origin's node.
/// * `code` - The code.
///
/// # Returns
///
/// The origin, or `None` for a code that is no origin's.
fn origin_of(m: &Mission, code: i32) -> Option<Origin> {
    Some(match code {
        XTCE_DYN_ORIGIN_DATA_SOURCE => Origin::DataSource,
        XTCE_DYN_ORIGIN_OPERATOR => Origin::Operator,
        XTCE_DYN_ORIGIN_RESTORE => Origin::Restore,
        // A packet's origin names no node here; the table refuses it
        // for any.
        XTCE_DYN_ORIGIN_PACKET => {
            Origin::Packet(m.node_from_raw(number(m), 0)?)
        }
        _ => return None,
    })
}

/// Gives the result of a table's error.
///
/// # Arguments
///
/// * `m` - The table's mission.
/// * `e` - The error.
///
/// # Returns
///
/// The result.
fn cvt_result(m: &Mission, e: &CvtError) -> xtce_dyn_result {
    let mission = number(m);
    let on = |error: i32, at: usize| xtce_dyn_result {
        mission,
        at,
        ..fail(XTCE_DYN_STATUS_TABLE, error)
    };
    let index = |s| Mission::slot_raw(s).1;
    match e {
        CvtError::Foreign => FOREIGN,
        CvtError::NoPacket => {
            fail(XTCE_DYN_STATUS_TABLE, XTCE_DYN_ERROR_CVT_NO_PACKET)
        }
        CvtError::Origin { slot, origin } => xtce_dyn_result {
            n: origin_code(Some(*origin)).0 as usize,
            ..on(XTCE_DYN_ERROR_CVT_ORIGIN, index(*slot))
        },
        CvtError::ReadOnly { slot } => {
            on(XTCE_DYN_ERROR_CVT_READ_ONLY, index(*slot))
        }
        CvtError::Set { slot, why } => xtce_dyn_result {
            mission,
            at: index(*slot),
            ..set_error(XTCE_DYN_STATUS_SET, why)
        },
        CvtError::HeldTwice {
            node,
            slot,
            unbuilt,
        } => xtce_dyn_result {
            n: usize::from(*unbuilt),
            node: Mission::node_raw(*node).1,
            ..on(XTCE_DYN_ERROR_CVT_HELD_TWICE, index(*slot))
        },
        CvtError::NotKept { slot, back } => xtce_dyn_result {
            n: *back as usize,
            ..on(XTCE_DYN_ERROR_CVT_NOT_KEPT, index(*slot))
        },
        CvtError::TooSmall { need } => xtce_dyn_result {
            n: *need,
            ..fail(XTCE_DYN_STATUS_TABLE, XTCE_DYN_ERROR_CVT_TOO_SMALL)
        },
        CvtError::Version { saved, supported } => xtce_dyn_result {
            n: usize::from(*saved),
            got_i: i64::from(*supported),
            ..fail(XTCE_DYN_STATUS_TABLE, XTCE_DYN_ERROR_CVT_VERSION)
        },
        CvtError::Digest { .. } => xtce_dyn_result {
            mission,
            ..fail(XTCE_DYN_STATUS_TABLE, XTCE_DYN_ERROR_CVT_DIGEST)
        },
        CvtError::Readings { point, .. } => xtce_dyn_result {
            mission,
            n: ISSUES
                .iter()
                .position(|i| i.tag == *point)
                .unwrap_or(usize::MAX),
            ..fail(XTCE_DYN_STATUS_TABLE, XTCE_DYN_ERROR_CVT_READINGS)
        },
        CvtError::Format { at, why } => xtce_dyn_result {
            n: *at,
            packet: SAVE_ERRORS
                .iter()
                .position(|w| w == why)
                .map_or(-1, |i| i as i32),
            ..fail(XTCE_DYN_STATUS_TABLE, XTCE_DYN_ERROR_CVT_FORMAT)
        },
        CvtError::Poisoned => {
            fail(XTCE_DYN_STATUS_TABLE, XTCE_DYN_ERROR_CVT_POISONED)
        }
        // A kind of error newer than this interface.
        _ => fail(XTCE_DYN_STATUS_INTERNAL, XTCE_DYN_ERROR_UNKNOWN),
    }
}

/// Gives a table's error back from the result that carries it, as far as
/// the result holds it: all but a digest's.
///
/// # Arguments
///
/// * `r` - The result.
/// * `m` - The mission, which a slot's or node's error needs.
///
/// # Returns
///
/// The error, or `None` where the result doesn't hold it whole.
fn cvt_error_of(r: &xtce_dyn_result, m: Option<&Mission>) -> Option<CvtError> {
    let slot = || m?.slot_from_raw(r.mission, r.at);
    Some(match r.error {
        XTCE_DYN_ERROR_CVT_NO_PACKET => CvtError::NoPacket,
        XTCE_DYN_ERROR_CVT_ORIGIN => CvtError::Origin {
            slot: slot()?,
            origin: origin_of(m?, i32::try_from(r.n).ok()?)?,
        },
        XTCE_DYN_ERROR_CVT_READ_ONLY => CvtError::ReadOnly { slot: slot()? },
        XTCE_DYN_ERROR_CVT_HELD_TWICE => CvtError::HeldTwice {
            node: m?.node_from_raw(r.mission, r.node)?,
            slot: slot()?,
            unbuilt: r.n != 0,
        },
        XTCE_DYN_ERROR_CVT_NOT_KEPT => CvtError::NotKept {
            slot: slot()?,
            back: u32::try_from(r.n).ok()?,
        },
        XTCE_DYN_ERROR_CVT_TOO_SMALL => CvtError::TooSmall { need: r.n },
        XTCE_DYN_ERROR_CVT_VERSION => CvtError::Version {
            saved: u16::try_from(r.n).ok()?,
            supported: u16::try_from(r.got_i).ok()?,
        },
        XTCE_DYN_ERROR_CVT_FORMAT => CvtError::Format {
            at: r.n,
            why: *SAVE_ERRORS.get(usize::try_from(r.packet).ok()?)?,
        },
        XTCE_DYN_ERROR_CVT_POISONED => CvtError::Poisoned,
        _ => return None,
    })
}

/// Writes the message of a table's error from the codes its result holds,
/// as the Rust table says it, naming its slot where the mission is
/// given.
///
/// # Arguments
///
/// * `r` - The result.
/// * `m` - The mission the call was given, or `None`.
/// * `f` - Where the text goes.
///
/// # Returns
///
/// Ok.
///
/// # Errors
///
/// What writing to `f` gives.
pub(super) fn describe_cvt(
    r: &xtce_dyn_result,
    m: Option<&Mission>,
    f: &mut dyn core::fmt::Write,
) -> core::fmt::Result {
    if let Some(e) = cvt_error_of(r, m) {
        return match m {
            Some(m) => m.write_cvt_error_as(&e, Spelling::C, f),
            None => write!(f, "{e}"),
        };
    }
    match r.error {
        XTCE_DYN_ERROR_CVT_DIGEST => {
            f.write_str(
                "the save is of a table of another mission: its digest, as \
                 xtce-digest computes it, isn't the mission's",
            )?;
            if let Some(m) = m {
                f.write_str(", which is ")?;
                for b in m.digest() {
                    write!(f, "{b:02x}")?;
                }
            }
            f.write_str(
                "; restore it with the documents it was saved with \
                 (xtce_dyn_cvt_restored's why names both digests)",
            )
        }
        XTCE_DYN_ERROR_CVT_READINGS => {
            f.write_str(
                "the save is of a table of the mission read with other \
                 --resolve-open readings than it is read with now",
            )?;
            if let Some(i) = ISSUES.get(r.n) {
                write!(f, ": the first that differs is {}'s", i.tag)?;
            }
            f.write_str(
                "; restore it into the mission read with the readings it \
                 was saved with (xtce_dyn_cvt_restored's why names both \
                 readings)",
            )
        }
        XTCE_DYN_ERROR_CVT_ORIGIN => write!(
            f,
            "{} isn't an origin a value can be set with: give \
             XTCE_DYN_ORIGIN_DATA_SOURCE or XTCE_DYN_ORIGIN_OPERATOR",
            r.n
        ),
        XTCE_DYN_ERROR_CVT_ENTRY_ROOM => write!(
            f,
            "the buffer given for the entry's string, binary or wide \
             integer values is too small: they take {} bytes, so give a \
             buffer at least that large",
            r.n
        ),
        e => write!(
            f,
            "the current value table refused the call (error {e} about slot \
             number {} of the mission; give the mission for its message)",
            r.at
        ),
    }
}

/// Copies a value out as a C datum, its bytes into a caller's buffer.
///
/// # Arguments
///
/// * `d`    - The value, or `None` for none.
/// * `buf`  - The rest of the caller's buffer.
/// * `need` - The bytes the entry's values take so far, to which the
///            value's are added.
///
/// # Returns
///
/// The datum, an integer 0 if there is no value or its bytes didn't fit,
/// and what is left of the buffer; or `None` for a value C has no kind
/// for.
fn copy_out<'a>(
    d: Option<Datum<'_>>,
    buf: &'a mut [u8],
    need: &mut usize,
) -> Option<(xtce_dyn_datum<'a>, &'a mut [u8])> {
    let Some(d) = d else {
        return Some((datum(XTCE_DYN_KIND_INT), buf));
    };
    let mut wide = [0u8; WIDE_BYTES];
    let c = c_datum(d, &mut wide)?;
    let b = c.bytes.as_slice();
    *need += b.len();
    if b.len() > buf.len() {
        return Some((datum(XTCE_DYN_KIND_INT), buf));
    }
    let (head, rest) = buf.split_at_mut(b.len());
    head.copy_from_slice(b);
    let out = xtce_dyn_datum {
        kind: c.kind,
        i: c.i,
        f: c.f,
        b: c.b,
        bytes: c_slice::Ref::from(&*head),
    };
    Some((out, rest))
}

/// Copies an entry out to C.
///
/// # Arguments
///
/// * `e`   - The entry.
/// * `buf` - Where its bytes go.
/// * `out` - Where the entry goes.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` with
/// `XTCE_DYN_ERROR_CVT_ENTRY_ROOM` if its bytes didn't fit, the rest of
/// the entry given all the same; or `XTCE_DYN_STATUS_INTERNAL` for a
/// value C has no kind for.
fn give_entry<'a>(
    e: &Entry<'_>,
    buf: &'a mut [u8],
    out: Out<'a, xtce_dyn_table_entry<'a>>,
) -> xtce_dyn_result {
    let mut need = 0;
    let room = buf.len();
    let raw = e.raw.value();
    let raw_state = match e.raw {
        RawValue::Value(_) => XTCE_DYN_RAW_VALUE,
        RawValue::NotYetEncoded => XTCE_DYN_RAW_NOT_YET_ENCODED,
        _ => XTCE_DYN_RAW_UNSET,
    };
    let Some((value, rest)) = copy_out(e.value, buf, &mut need) else {
        return unknown(out);
    };
    let Some((raw, _)) = copy_out(raw, rest, &mut need) else {
        return unknown(out);
    };
    let (origin, node) = origin_code(e.origin);
    let state = match e.state {
        State::Initial => XTCE_DYN_STATE_INITIAL,
        State::Recorded => XTCE_DYN_STATE_RECORDED,
        _ => XTCE_DYN_STATE_UNSET,
    };
    let validity = match e.validity {
        Validity::Valid => XTCE_DYN_VALIDITY_VALID,
        Validity::Invalid => XTCE_DYN_VALIDITY_INVALID,
        _ => XTCE_DYN_VALIDITY_UNJUDGED,
    };
    out.write(xtce_dyn_table_entry {
        state,
        value,
        raw_state,
        raw,
        origin,
        node,
        time: e.time.map_or(0, |Time(t)| t),
        validity,
        sequence: e.sequence,
        need,
    });
    // A value whose bytes didn't fit was given as an integer 0.
    if need <= room {
        OK
    } else {
        xtce_dyn_result {
            n: need,
            ..fail(XTCE_DYN_STATUS_ARGUMENT, XTCE_DYN_ERROR_CVT_ENTRY_ROOM)
        }
    }
}

/// Gives an empty entry, for a value C has no kind for.
///
/// # Arguments
///
/// * `out` - Where the entry goes.
///
/// # Returns
///
/// `XTCE_DYN_STATUS_INTERNAL` with `XTCE_DYN_ERROR_UNKNOWN`.
fn unknown(out: Out<'_, xtce_dyn_table_entry<'_>>) -> xtce_dyn_result {
    out.write(empty_entry());
    fail(XTCE_DYN_STATUS_INTERNAL, XTCE_DYN_ERROR_UNKNOWN)
}

/// Gives the entry a failed call gives: an unset slot's.
///
/// # Returns
///
/// The entry.
fn empty_entry() -> xtce_dyn_table_entry<'static> {
    xtce_dyn_table_entry {
        state: XTCE_DYN_STATE_UNSET,
        value: datum(XTCE_DYN_KIND_INT),
        raw_state: XTCE_DYN_RAW_UNSET,
        raw: datum(XTCE_DYN_KIND_INT),
        origin: XTCE_DYN_ORIGIN_NONE,
        node: origin_code(None).1,
        time: 0,
        validity: XTCE_DYN_VALIDITY_UNJUDGED,
        sequence: 0,
        need: 0,
    }
}

/// Makes a current value table for a mission, with an entry for every
/// slot, each holding its initialValue where it has one, and every ring
/// of earlier values the mission's references read, so that nothing the
/// table does afterwards allocates.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `out` - Where the table goes, to free with `xtce_dyn_cvt_free`; NULL
///           on failure.
///
/// # Returns
///
/// Success, `XTCE_DYN_STATUS_TABLE`, or `XTCE_DYN_STATUS_INTERNAL`.
#[ffi_export]
pub fn xtce_dyn_cvt_new(
    m: &xtce_dyn_mission,
    out: Out<'_, Option<repr_c::Box<xtce_dyn_cvt>>>,
) -> xtce_dyn_result {
    let out = out.write(None);
    super::guard(move || match m.m.cvt() {
        Ok(t) => {
            *out = Some(
                Box::new(xtce_dyn_cvt {
                    t,
                    m: Arc::clone(&m.m),
                })
                .into(),
            );
            OK
        }
        Err(e) => cvt_result(&m.m, &e),
    })
}

/// Frees a current value table.
///
/// # Arguments
///
/// * `t` - The table, or NULL.
#[ffi_export]
pub fn xtce_dyn_cvt_free(t: Option<repr_c::Box<xtce_dyn_cvt>>) {
    drop(t);
}

/// Copies a slot's entry out of a table: its value, raw value and
/// record, as one state of the table.
///
/// # Arguments
///
/// * `t`   - The table.
/// * `h`   - The slot.
/// * `out` - Where the entry goes; an unset slot's on failure.
/// * `buf` - Where a string's, binary value's or wide integer's bytes go,
///           the value's first, then the raw value's; the entry's datums
///           point into it.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` for a slot of another mission, or
/// with `XTCE_DYN_ERROR_CVT_ENTRY_ROOM` for a buffer too small for the
/// bytes, whose count the result's `n` and the entry's `need` give, the
/// rest of the entry given all the same; `XTCE_DYN_STATUS_TABLE` for a
/// poisoned table.
#[ffi_export]
pub fn xtce_dyn_cvt_entry<'a>(
    t: &xtce_dyn_cvt,
    h: xtce_dyn_slot,
    out: Out<'a, xtce_dyn_table_entry<'a>>,
    buf: c_slice::Mut<'a, u8>,
) -> xtce_dyn_result {
    look(t, h, 0, out, buf)
}

/// Copies a value recorded before a slot's latest out of a table, from
/// the slot's ring of earlier values: what a negative instance reads.
///
/// # Arguments
///
/// * `t`    - The table.
/// * `h`    - The slot.
/// * `back` - How many values before the latest: 1 for the one before
///            it.
/// * `out`  - Where the entry goes: an unset one while fewer values than
///            that have come, and on failure.
/// * `buf`  - Where its bytes go, as `xtce_dyn_cvt_entry` puts them.
///
/// # Returns
///
/// As `xtce_dyn_cvt_entry`'s; `XTCE_DYN_STATUS_TABLE` with
/// `XTCE_DYN_ERROR_CVT_NOT_KEPT` for more values back than the table
/// keeps of the slot, or 0.
#[ffi_export]
pub fn xtce_dyn_cvt_earlier<'a>(
    t: &xtce_dyn_cvt,
    h: xtce_dyn_slot,
    back: u32,
    out: Out<'a, xtce_dyn_table_entry<'a>>,
    buf: c_slice::Mut<'a, u8>,
) -> xtce_dyn_result {
    if back == 0 {
        out.write(empty_entry());
        return match slot(&t.m, h) {
            Some(s) => cvt_result(&t.m, &CvtError::NotKept { slot: s, back }),
            None => FOREIGN,
        };
    }
    look(t, h, back, out, buf)
}

/// Copies an entry, the latest or an earlier one, out of a table.
///
/// # Arguments
///
/// * `t`    - The table.
/// * `h`    - The slot.
/// * `back` - How many values before the latest; 0 for the latest.
/// * `out`  - Where the entry goes.
/// * `buf`  - Where its bytes go.
///
/// # Returns
///
/// As `xtce_dyn_cvt_entry`'s and `xtce_dyn_cvt_earlier`'s.
fn look<'a>(
    t: &xtce_dyn_cvt,
    h: xtce_dyn_slot,
    back: u32,
    out: Out<'a, xtce_dyn_table_entry<'a>>,
    buf: c_slice::Mut<'a, u8>,
) -> xtce_dyn_result {
    let Some(s) = slot(&t.m, h) else {
        out.write(empty_entry());
        return FOREIGN;
    };
    let read = match t.t.read() {
        Ok(r) => r,
        Err(e) => {
            out.write(empty_entry());
            return cvt_result(&t.m, &e);
        }
    };
    let got = if back == 0 {
        read.entry(s)
    } else {
        read.earlier(s, back)
    };
    match got {
        Ok(e) => give_entry(&e, buf.as_slice(), out),
        Err(e) => {
            out.write(empty_entry());
            cvt_result(&t.m, &e)
        }
    }
}

/// Records the values of the packet last unpacked into a scratch in a
/// table, all at once: each slot the packet set gets the packet's value,
/// origin `XTCE_DYN_ORIGIN_PACKET`, the time given, and one more in its
/// sequence.
///
/// # Arguments
///
/// * `t`       - The table.
/// * `scratch` - What unpacking gave.
/// * `time`    - The time to record the values with, in nanoseconds from
///               an epoch the program chooses.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` for a scratch of another mission;
/// `XTCE_DYN_STATUS_TABLE` for a scratch with no packet decoded whole,
/// a packet holding a parameter conditions read from the table more than
/// once, or a poisoned table. The table is unchanged after a failure.
#[ffi_export]
pub fn xtce_dyn_cvt_commit(
    t: &xtce_dyn_cvt,
    scratch: &xtce_dyn_scratch,
    time: i64,
) -> xtce_dyn_result {
    super::guard(|| match t.t.commit(&scratch.s, Time(time)) {
        Ok(()) => OK,
        Err(e) => cvt_result(&t.m, &e),
    })
}

/// Records a value the program gives for a slot in a table: the value,
/// the origin and time given, and one more in its sequence. Its raw
/// value is as `xtce_dyn_store_set` leaves it: the value itself where its
/// type has no calibrator, and none until something encodes it for a
/// calibrated value or a time.
///
/// # Arguments
///
/// * `t`      - The table.
/// * `h`      - The slot.
/// * `d`      - The value.
/// * `time`   - The time to record it with.
/// * `origin` - What gives it: `XTCE_DYN_ORIGIN_DATA_SOURCE` or
///              `XTCE_DYN_ORIGIN_OPERATOR`.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_ARGUMENT` for a slot of another mission or
/// a NULL value; `XTCE_DYN_STATUS_SET` for a value the slot can't hold;
/// `XTCE_DYN_STATUS_TABLE` for another origin, a `readOnly` parameter set
/// other than as its data source, or a poisoned table. The table is
/// unchanged after a failure.
#[ffi_export]
pub fn xtce_dyn_cvt_set<'a>(
    t: &xtce_dyn_cvt,
    h: xtce_dyn_slot,
    d: Option<&'a xtce_dyn_datum<'a>>,
    time: i64,
    origin: i32,
) -> xtce_dyn_result {
    super::guard(|| {
        let Some(s) = slot(&t.m, h) else {
            return FOREIGN;
        };
        let Some(d) = d else {
            return NULL;
        };
        let by = match origin {
            XTCE_DYN_ORIGIN_DATA_SOURCE => Origin::DataSource,
            XTCE_DYN_ORIGIN_OPERATOR => Origin::Operator,
            other => {
                let Some(by) = origin_of(&t.m, other) else {
                    return xtce_dyn_result {
                        mission: number(&t.m),
                        at: Mission::slot_raw(s).1,
                        n: usize::try_from(other).unwrap_or(usize::MAX),
                        ..fail(XTCE_DYN_STATUS_TABLE, XTCE_DYN_ERROR_CVT_ORIGIN)
                    };
                };
                by
            }
        };
        let mut wide = None;
        let v = match given_value(d, &mut wide) {
            Ok(v) => v,
            Err(r) => return r,
        };
        match t.t.set(s, v, Time(time), by) {
            Ok(()) => OK,
            Err(e) => cvt_result(&t.m, &e),
        }
    })
}

/// Gives the most bytes a save of a table takes, fixed when it is made.
///
/// # Arguments
///
/// * `t` - The table.
///
/// # Returns
///
/// The bytes.
#[ffi_export]
pub fn xtce_dyn_cvt_save_size(t: &xtce_dyn_cvt) -> usize {
    t.t.save_size()
}

/// Saves a table's persistent values into a buffer, as one state of the
/// table, for `xtce_dyn_cvt_restored` to read back: every entry of a
/// parameter whose `persistence` isn't false, with its record, and the
/// mission's digest.
///
/// # Arguments
///
/// * `t`   - The table.
/// * `buf` - Where the save goes: `xtce_dyn_cvt_save_size` bytes are
///           always enough.
/// * `len` - Where the bytes the save took go, or NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_TABLE` for a buffer too small, with the
/// bytes needed in the result's `n`, or a poisoned table.
#[ffi_export]
pub fn xtce_dyn_cvt_save(
    t: &xtce_dyn_cvt,
    buf: c_slice::Mut<'_, u8>,
    len: Option<&mut usize>,
) -> xtce_dyn_result {
    super::guard(|| {
        let (r, n) = match t.t.save_into(buf.as_slice()) {
            Ok(n) => (OK, n),
            Err(e) => (cvt_result(&t.m, &e), 0),
        };
        if let Some(len) = len {
            *len = n;
        }
        r
    })
}

/// Makes a current value table from a save of one, as
/// `xtce_dyn_cvt_save` wrote it: each saved entry with its value, raw
/// value and record, of origin `XTCE_DYN_ORIGIN_RESTORE`; every other
/// entry as `xtce_dyn_cvt_new` makes it.
///
/// # Arguments
///
/// * `m`       - The mission, whose documents and `--resolve-open`
///               readings must be those the save was made with.
/// * `bytes`   - The save.
/// * `out`     - Where the table goes, to free with `xtce_dyn_cvt_free`;
///               NULL on failure.
/// * `why`     - Where the whole message goes on failure, naming both
///               digests of a save of another mission, or the point and
///               both readings of one made under other readings.
/// * `why_len` - Where the bytes the message takes go, or NULL.
///
/// # Returns
///
/// Success; `XTCE_DYN_STATUS_TABLE` for bytes that aren't a save, a save
/// of another version of the format, of another mission, or of the
/// mission read with other `--resolve-open` readings;
/// `XTCE_DYN_STATUS_SET` for a saved value its slot refuses.
#[ffi_export]
pub fn xtce_dyn_cvt_restored(
    m: &xtce_dyn_mission,
    bytes: c_slice::Ref<'_, u8>,
    out: Out<'_, Option<repr_c::Box<xtce_dyn_cvt>>>,
    why: c_slice::Mut<'_, u8>,
    why_len: Option<&mut usize>,
) -> xtce_dyn_result {
    let out = out.write(None);
    let told = Told::new(why, why_len);
    super::guard(move || match m.m.cvt_restored(bytes.as_slice()) {
        Ok(t) => {
            *out = Some(
                Box::new(xtce_dyn_cvt {
                    t,
                    m: Arc::clone(&m.m),
                })
                .into(),
            );
            tell(told, &"");
            OK
        }
        Err(e) => {
            tell(told, &Said { m: &m.m, e: &e });
            cvt_result(&m.m, &e)
        }
    })
}

/// A table's error, displayed as the C bridge words it.
struct Said<'a> {
    /// The table's mission, which names the error's slot.
    m: &'a Mission,
    /// The error.
    e: &'a CvtError,
}

impl core::fmt::Display for Said<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.m.write_cvt_error_as(self.e, Spelling::C, f)
    }
}

/// Unpacks a packet as `xtce_dyn_unpack` does, reading each value a
/// condition of it reads that the packet doesn't hold from a current
/// value table, under the table's read lock for the call.
///
/// # Arguments
///
/// * `m`       - The mission.
/// * `n`       - The container or meta-command.
/// * `data`    - The packet.
/// * `t`       - The table.
/// * `scratch` - Where its values go.
/// * `out`     - Where the node it turned out to be goes, or NULL.
///
/// # Returns
///
/// As `xtce_dyn_unpack`'s; `XTCE_DYN_STATUS_TABLE` for a poisoned table.
#[ffi_export]
pub fn xtce_dyn_unpack_with(
    m: &xtce_dyn_mission,
    n: xtce_dyn_node,
    data: c_slice::Ref<'_, u8>,
    t: &xtce_dyn_cvt,
    scratch: &mut xtce_dyn_scratch,
    out: Option<&mut xtce_dyn_node>,
) -> xtce_dyn_result {
    decode_with(m, n, data, t, scratch, out, false)
}

/// Recognises and unpacks a packet as `xtce_dyn_classify` does, reading
/// each value a condition of it reads that the packet doesn't hold from a
/// current value table, under the table's read lock for the call.
///
/// # Arguments
///
/// * `m`       - The mission.
/// * `n`       - The container or meta-command to start from.
/// * `data`    - The packet.
/// * `t`       - The table.
/// * `scratch` - Where its values go.
/// * `out`     - Where the node it turned out to be goes, or NULL.
///
/// # Returns
///
/// As `xtce_dyn_classify`'s; `XTCE_DYN_STATUS_TABLE` for a poisoned
/// table.
#[ffi_export]
pub fn xtce_dyn_classify_with(
    m: &xtce_dyn_mission,
    n: xtce_dyn_node,
    data: c_slice::Ref<'_, u8>,
    t: &xtce_dyn_cvt,
    scratch: &mut xtce_dyn_scratch,
    out: Option<&mut xtce_dyn_node>,
) -> xtce_dyn_result {
    decode_with(m, n, data, t, scratch, out, true)
}

/// Unpacks or classifies a packet reading a table.
///
/// # Arguments
///
/// * `m`        - The mission.
/// * `n`        - The container or meta-command.
/// * `data`     - The packet.
/// * `t`        - The table.
/// * `scratch`  - Where its values go.
/// * `out`      - Where the node it turned out to be goes, or `None`.
/// * `classify` - Whether to classify rather than unpack.
///
/// # Returns
///
/// Success, or a failure's result.
fn decode_with(
    m: &xtce_dyn_mission,
    n: xtce_dyn_node,
    data: c_slice::Ref<'_, u8>,
    t: &xtce_dyn_cvt,
    scratch: &mut xtce_dyn_scratch,
    out: Option<&mut xtce_dyn_node>,
    classify: bool,
) -> xtce_dyn_result {
    super::guard(|| {
        let Some(n) = node(&m.m, n) else {
            return FOREIGN;
        };
        let read = match t.t.read() {
            Ok(r) => r,
            Err(e) => return cvt_result(&t.m, &e),
        };
        let bytes = data.as_slice();
        let got = if classify {
            m.m.classify_with(n, bytes, &read, &mut scratch.s)
        } else {
            m.m.unpack_with(n, bytes, &read, &mut scratch.s)
        };
        match got {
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

/// Measures a packet as `xtce_dyn_measure` does, reading each value a
/// condition of it reads that the packet doesn't hold from a current
/// value table, under the table's read lock for the call.
///
/// # Arguments
///
/// * `m`       - The mission.
/// * `n`       - The container.
/// * `data`    - The bytes so far.
/// * `t`       - The table.
/// * `scratch` - Working space.
/// * `what`    - Where what was found goes: an `XTCE_DYN_MEASURED_`
///               constant.
/// * `count`   - Where its count goes.
///
/// # Returns
///
/// Success, or a failure's result.
#[ffi_export]
pub fn xtce_dyn_measure_with(
    m: &xtce_dyn_mission,
    n: xtce_dyn_node,
    data: c_slice::Ref<'_, u8>,
    t: &xtce_dyn_cvt,
    scratch: &mut xtce_dyn_scratch,
    what: Option<&mut xtce_dyn_measured>,
    count: Option<&mut usize>,
) -> xtce_dyn_result {
    super::guard(|| {
        let (Some(what), Some(count)) = (what, count) else {
            return NULL;
        };
        let Some(n) = node(&m.m, n) else {
            return FOREIGN;
        };
        let read = match t.t.read() {
            Ok(r) => r,
            Err(e) => return cvt_result(&t.m, &e),
        };
        match m.m.measure_with(n, data.as_slice(), &read, &mut scratch.s) {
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

/// Packs a packet as `xtce_dyn_pack` does, reading each value a
/// condition of it reads that the packet doesn't carry, such as a command
/// container entry's IncludeCondition on a parameter, from a current
/// value table, under the table's read lock for the call.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `n`   - The container or meta-command.
/// * `s`   - The store of the packet's values.
/// * `t`   - The table.
/// * `out` - Where the packet's bytes go: the store's, valid until it is
///           next packed with or freed.
///
/// # Returns
///
/// As `xtce_dyn_pack`'s; `XTCE_DYN_STATUS_TABLE` for a poisoned table.
#[ffi_export]
pub fn xtce_dyn_pack_with<'a>(
    m: &xtce_dyn_mission,
    n: xtce_dyn_node,
    s: &'a mut xtce_dyn_store,
    t: &xtce_dyn_cvt,
    out: Out<'a, c_slice::Ref<'a, u8>>,
) -> xtce_dyn_result {
    let empty = || c_slice::Ref::from(&[][..]);
    let Some(n) = node(&m.m, n) else {
        out.write(empty());
        return FOREIGN;
    };
    let s = &mut *s;
    let mine = s.mission == Mission::node_raw(n).0;
    if mine && m.m.max_bytes(n).is_some_and(|b| b > s.out.capacity()) {
        out.write(empty());
        return fail(XTCE_DYN_STATUS_INTERNAL, XTCE_DYN_ERROR_NO_ROOM);
    }
    let read = match t.t.read() {
        Ok(r) => r,
        Err(e) => {
            out.write(empty());
            return cvt_result(&t.m, &e);
        }
    };
    match m.m.pack_with(n, &s.s, &read, &mut s.out) {
        Ok(b) => {
            out.write(b.into());
            OK
        }
        Err(e) => {
            out.write(empty());
            run_error(&m.m, &e, Some(n))
        }
    }
}

// The table and its results are shared between threads: keep them so.
const _: fn() = || {
    /// Compiles only for a type that may be sent and shared between
    /// threads.
    fn shared<T: Send + Sync>() {}
    shared::<xtce_dyn_cvt>();
};
