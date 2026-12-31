//! Errors: `xtce_pk_error`, its codes, and the conversion of the Rust
//! runtime's [`PacketError`] to them.

use core::ffi::c_int;
use core::fmt::Write;

use safer_ffi::prelude::*;
use tcsxtce::flat::Text;
use tcsxtce::packet::{self, OutputError, PacketError};

/// The name of a field, container or criterion, as C gives one: a
/// NUL-terminated string constant, or NULL.
pub type Name = Option<char_p::Ref<'static>>;

/// The field name the bridge gives the Rust runtime in place of C's own,
/// which it puts back in the errors the Rust runtime gives: a string no
/// field has.
pub const FIELD: &str = "\u{0}tcsxtce-c: the C caller's field";

/// The packet decoded or encoded with no error.
pub const XTCE_PK_OK: c_int = 0;
/// The packet ends before a field does.
pub const XTCE_PK_TRUNCATED: c_int = 1;
/// A field is placed before the start of the packet, or before the end
/// of the fields before it.
pub const XTCE_PK_BAD_POSITION: c_int = 2;
/// No container derived from one matches.
pub const XTCE_PK_NO_MATCH: c_int = 3;
/// A restriction criterion isn't met.
pub const XTCE_PK_MISMATCH: c_int = 4;
/// A value is outside its range or encoding.
pub const XTCE_PK_OUT_OF_RANGE: c_int = 5;
/// A string is invalid.
pub const XTCE_PK_INVALID_STRING: c_int = 6;
/// A string or binary value is too long for its encoding.
pub const XTCE_PK_TOO_LONG: c_int = 7;
/// A value is outside its calibration range.
pub const XTCE_PK_CALIBRATION: c_int = 8;
/// A calibrator isn't inverted for encoding: it can't be, or
/// `--resolve-open calibrator-inverse:reject` refuses to (undefined 158).
pub const XTCE_PK_NOT_INVERTIBLE: c_int = 9;
/// A value its include condition needs is missing.
pub const XTCE_PK_MISSING: c_int = 10;
/// A size or count is invalid.
pub const XTCE_PK_BAD_SIZE: c_int = 11;
/// A length field doesn't match the packet.
pub const XTCE_PK_BAD_LENGTH: c_int = 12;
/// The bits of a field are no value of its encoding.
pub const XTCE_PK_INVALID_VALUE: c_int = 13;
/// A checksum doesn't match.
pub const XTCE_PK_BAD_CHECKSUM: c_int = 14;
/// No function is registered for a custom algorithm.
pub const XTCE_PK_NO_ALGORITHM: c_int = 15;
/// Bits no entry occupies aren't zero.
pub const XTCE_PK_UNUSED: c_int = 16;
/// The output buffer is too small.
pub const XTCE_PK_NO_SPACE: c_int = 17;
/// The criteria of more than one derived container or meta-command hold.
/// Not 18, which the run-time codec's C bridge gives a field with no
/// value (`XTCE_DYN_PACKET_UNSET`).
pub const XTCE_PK_AMBIGUOUS: c_int = 19;
/// The derived containers whose criteria hold, which `--resolve-open
/// dynamic-match:overlay` lays over one another, disagree: in the bits
/// they give where they overlap, or in the values of a parameter they
/// both hold.
pub const XTCE_PK_BAD_OVERLAY: c_int = 20;
/// When encoding, a field has a value, but it is left out of the packet,
/// as an include condition doesn't hold or another alternative was
/// chosen, and the value would be lost (`--resolve-open
/// excluded-value:runtime-error`).
pub const XTCE_PK_EXCLUDED: c_int = 21;
/// When decoding, a string holds no terminator within the bytes it is
/// given, where one must end it (`--resolve-open
/// missing-terminator:runtime-error`, or a fixed size its terminator
/// always follows under `string-size-includes:counted-apart`).
pub const XTCE_PK_UNTERMINATED: c_int = 22;
/// When decoding, an include condition compares an argument decoding
/// doesn't hold where the condition is, one whose entry comes after it in
/// the command (`--resolve-open forward-condition:given-value`) or one no
/// entry places (`--resolve-open
/// condition-unplaced-argument:argument-value`): such a command can be
/// built but not decoded.
pub const XTCE_PK_UNDECODABLE: c_int = 23;
/// A value can't be shown as text as its type's NumberFormat asks: under
/// a `reject` reading of one of the `--resolve-open` settings of
/// NumberFormat, under `number-format-overflow:value-error`, or at a
/// point tcs-xtce doesn't support, such as a fraction in a base other
/// than 10.
pub const XTCE_PK_UNFORMATTABLE: c_int = 24;
/// An operation of a MathOperation that XTCE leaves undefined, such as `/`
/// by 0, gives the value (`--resolve-open
/// undefined-arithmetic:runtime-error`).
pub const XTCE_PK_UNDEFINED: c_int = 25;
/// An alarm monitor can't judge a value's ChangeAlarmRanges, whose change
/// is a percentage of the earlier sample, as that sample is 0.
pub const XTCE_PK_PERCENT_OF_ZERO: c_int = 26;
/// When decoding a whole packet, the bytes given go on after the packet
/// ends (`--resolve-open trailing-data:runtime-error`).
pub const XTCE_PK_TRAILING: c_int = 27;
/// A CRC that takes its data in little-endian words covers data that
/// isn't a whole number of them, under `--resolve-open
/// data-reflect-tail:reject` (incomplete 23): `bits` and `word` say how
/// long each is.
pub const XTCE_PK_PART_WORD: c_int = 28;
/// The document gives the field a transform algorithm only the other
/// way: a FromBinaryTransformAlgorithm and no ToBinaryTransformAlgorithm
/// to encode it, or the reverse to decode it.
pub const XTCE_PK_ONE_WAY: c_int = 29;
/// When decoding, the value the packet holds of a parameter whose
/// ParameterProperties give dataSource `constant` isn't its current
/// value, its initialValue (`--resolve-open
/// constant-changed:runtime-error`, undefined 176): `detail` is the
/// canonical text of that value, `found` the start of the packet's.
pub const XTCE_PK_CHANGED: c_int = 30;

/// The size of [`xtce_pk_error::found`]: the most bytes of a value's text
/// an error keeps, the `...` that marks a cut, and the NUL after them.
pub const XTCE_PK_FOUND_SIZE: usize = packet::FOUND_ROOM + 1;
/// When encoding, an array argument whose size is known only when the
/// command is sent has too few elements to hold the one an
/// ArgumentAssignment gives a value, under `--resolve-open
/// assignment-variable-element:refuse-if-short` (undefined 175): `bits`
/// gives the element's place, counted from 0, and `word` the elements the
/// array has.
pub const XTCE_PK_SHORT_ARRAY: c_int = 31;
/// When decoding or encoding, a condition reads a parameter from the
/// current value table, which has no value of it yet, under
/// `--resolve-open no-value-yet-decode:packet-error` (undefined 129):
/// `detail` names the parameter. Only the run-time codec gives it.
pub const XTCE_PK_NO_VALUE_YET: c_int = 32;
/// When finding a stream's frames, its InvertAlgorithm reported that it
/// can't say what a bit or level is once AutoInvert has inverted the
/// stream: `field` names the stream, `detail` the algorithm, and `bits`
/// the bit or level it was given.
pub const XTCE_PK_INVERT_FAILED: c_int = 33;
/// When finding a stream's frames, its InvertAlgorithm answered a value
/// that is neither 0 nor 1: `field` names the stream, `detail` the
/// algorithm, `bits` the bit or level it was given and `word` its
/// answer.
pub const XTCE_PK_INVERT_ANSWER: c_int = 34;
/// A custom algorithm in a criterion reported that it can't say whether
/// the criterion holds (its C function returned false): `field` names the
/// algorithm.
pub const XTCE_PK_CRITERION_FAILED: c_int = 35;
/// A value's custom alarm algorithm reported that it can't give a level
/// (its C function returned false): `field` names the value and `detail`
/// the algorithm.
pub const XTCE_PK_ALARM_FAILED: c_int = 36;
/// A value's custom alarm algorithm gave a level above 5, severe, which
/// is no alarm level: `field` names the value, `detail` the algorithm and
/// `bits` the level it gave.
pub const XTCE_PK_ALARM_LEVEL: c_int = 37;
/// A checksum's custom algorithm reported that it can't compute the
/// checksum (its C function returned false): `field` names the checksum
/// field and `detail` the algorithm.
pub const XTCE_PK_CHECKSUM_FAILED: c_int = 38;
/// A CustomStream's DecodingAlgorithm reported that it can't decode the
/// bytes it was given (its C function returned false), which stopped the
/// stream: `field` names the stream and `detail` the algorithm.
pub const XTCE_PK_DECODE_FAILED: c_int = 39;
/// When finding a fixed frame stream's frames, the bytes would complete a
/// frame whose sync pattern was found outside Lock, which
/// `--resolve-open frames-given:reject` refuses: `field` names the
/// stream, `detail` the state the pattern was found in (Search, Verify or
/// Check), and `bits` the bit of the stream the frame starts at.
pub const XTCE_PK_FRAME_OUTSIDE_LOCK: c_int = 40;
/// Binary data whose size another value gives in bits isn't whole bytes
/// in the packet, and more of the packet follows it or measures it, which
/// `--resolve-open binary-span:reject` refuses (incomplete 6): `field`
/// names what follows it, or the data itself.
pub const XTCE_PK_BINARY_SPAN: c_int = 41;
/// When finding a variable frame stream's frames, the bytes complete a
/// frame between flags longer than the largest container the stream
/// holds, which `--resolve-open frame-too-long:reject` refuses
/// (undefined 193): `field` names the stream, and `bits` the most bits a
/// frame may have.
pub const XTCE_PK_FRAME_TOO_LONG: c_int = 42;

/// Why a packet could not be decoded or encoded, as C code lays it out
/// and reads it.
#[derive_ReprC]
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct xtce_pk_error {
    /// An `XTCE_PK_*` code.
    pub code: c_int,
    /// The field or container involved, a string constant, or NULL.
    pub field: Name,
    /// The criterion of a Mismatch, why an Excluded's field is left
    /// out, the include condition an Undecodable can't test, why an
    /// Unformattable's value can't be shown, the operation an Undefined
    /// applies, the canonical text of the value a Changed's field must
    /// have, the parameter a NoValueYet's condition reads, the
    /// InvertAlgorithm of an InvertFailed or an InvertAnswer, the custom
    /// algorithm of an AlarmFailed, an AlarmLevel or a ChecksumFailed, the
    /// DecodingAlgorithm of a DecodeFailed, or the state a
    /// FrameOutsideLock's frame was found in, a string constant, or
    /// NULL.
    pub detail: Name,
    /// For `XTCE_PK_PART_WORD`, the bits of data the CRC covers; for
    /// `XTCE_PK_SHORT_ARRAY`, the place of the element assigned, counted
    /// from 0; for `XTCE_PK_INVERT_FAILED` and `XTCE_PK_INVERT_ANSWER`,
    /// the bit or level the InvertAlgorithm was given; for
    /// `XTCE_PK_ALARM_LEVEL`, the level the algorithm gave; for
    /// `XTCE_PK_FRAME_OUTSIDE_LOCK`, the bit of the stream the frame
    /// starts at; for `XTCE_PK_FRAME_TOO_LONG`, the most bits a frame may
    /// have; 0 for the others.
    pub bits: usize,
    /// For `XTCE_PK_PART_WORD`, the bits in each word the CRC takes its
    /// data in; for `XTCE_PK_SHORT_ARRAY`, the elements the array has;
    /// for `XTCE_PK_INVERT_ANSWER`, the InvertAlgorithm's answer; 0 for
    /// the others.
    pub word: usize,
    /// For `XTCE_PK_CHANGED`, the start of the canonical text of the
    /// value the packet holds, `...` after it where it was cut,
    /// NUL-terminated; empty for the others.
    pub found: [u8; XTCE_PK_FOUND_SIZE],
}

/// Gives the text of the value an error found, as C holds it.
///
/// # Arguments
///
/// * `found` - The error's `found`.
///
/// # Returns
///
/// The text, up to its NUL; empty if it isn't UTF-8, which only a caller
/// that wrote into it itself can make it.
fn found_text(found: &[u8]) -> &str {
    let end = found.iter().position(|&b| b == 0).unwrap_or(found.len());
    core::str::from_utf8(&found[..end]).unwrap_or("")
}

/// Puts the text of the value an error found where C holds it.
///
/// # Arguments
///
/// * `found` - The error's `found`.
/// * `text`  - The text, at most [`packet::FOUND_ROOM`] bytes.
fn set_found(found: &mut [u8; XTCE_PK_FOUND_SIZE], text: &str) {
    *found = [0; XTCE_PK_FOUND_SIZE];
    let n = text.len().min(packet::FOUND_ROOM);
    found[..n].copy_from_slice(&text.as_bytes()[..n]);
}

/// Gives the C name of a field name that the Rust runtime chose itself,
/// rather than taking the C caller's.
///
/// # Arguments
///
/// * `s` - The Rust runtime's name.
///
/// # Returns
///
/// The same name as a C string constant, or `None` if it isn't one the
/// bridge knows.
fn static_name(s: &str) -> Name {
    if s == tcsxtce::writer::PACKET {
        return Some(c!("packet"));
    }
    // An Undefined's operation, as the runtime's NUL-ended copy.
    if let Some(i) = packet::UNDEFINED_OPERATIONS.iter().position(|o| *o == s) {
        return char_p::Ref::try_from(packet::UNDEFINED_OPERATIONS_NUL[i]).ok();
    }
    // An Unformattable's reason.
    tcsxtce::numfmt::REASONS
        .iter()
        .find(|(text, _)| *text == s)
        .and_then(|(_, nul)| char_p::Ref::try_from(*nul).ok())
}

/// Gives the C name for a name in an error of the Rust runtime.
///
/// # Arguments
///
/// * `s` - The name in the error.
/// * `f` - The C caller's name, which [`FIELD`] stands for.
///
/// # Returns
///
/// The C name: `f` for [`FIELD`] or a name the bridge doesn't know.
fn c_name(s: &str, f: Name) -> Name {
    if s == FIELD {
        f
    } else {
        static_name(s).or(f)
    }
}

/// Gives the C code of the error that made an algorithm's output fail,
/// the code of the [`PacketError`] of the same kind.
///
/// # Arguments
///
/// * `e` - Why the output failed.
///
/// # Returns
///
/// The `XTCE_PK_*` code whose kind is `e.kind()`.
pub fn output_error_code(e: OutputError) -> c_int {
    match e {
        OutputError::InvalidValue => XTCE_PK_INVALID_VALUE,
        OutputError::Calibration => XTCE_PK_CALIBRATION,
        OutputError::Undefined => XTCE_PK_UNDEFINED,
        // OutputError is non_exhaustive, so a kind added later reaches
        // here until it is given its own arm; the test below checks
        // every one in OutputError::ALL.
        _ => XTCE_PK_OUT_OF_RANGE,
    }
}

/// Gives the C code of an error of the Rust runtime, and the names in it.
///
/// # Arguments
///
/// * `e` - The error.
///
/// # Returns
///
/// The code, the field or container the error names, and the criterion
/// of a Mismatch, why an Excluded's field is left out, the include
/// condition an Undecodable can't test, why an Unformattable's value
/// can't be shown, the operation an Undefined applies, the value a
/// Changed's field must have, or the parameter a NoValueYet's condition
/// reads.
pub fn parts(e: &PacketError) -> (c_int, &'static str, Option<&'static str>) {
    match *e {
        PacketError::Truncated { field } => (XTCE_PK_TRUNCATED, field, None),
        PacketError::BadPosition { field } => {
            (XTCE_PK_BAD_POSITION, field, None)
        }
        PacketError::NoMatch { container } => {
            (XTCE_PK_NO_MATCH, container, None)
        }
        PacketError::Mismatch {
            container,
            criterion,
        } => (XTCE_PK_MISMATCH, container, Some(criterion)),
        PacketError::OutOfRange { field } => {
            (XTCE_PK_OUT_OF_RANGE, field, None)
        }
        PacketError::InvalidString { field } => {
            (XTCE_PK_INVALID_STRING, field, None)
        }
        PacketError::TooLong { field } => (XTCE_PK_TOO_LONG, field, None),
        PacketError::Calibration { field } => {
            (XTCE_PK_CALIBRATION, field, None)
        }
        PacketError::NotInvertible { field } => {
            (XTCE_PK_NOT_INVERTIBLE, field, None)
        }
        // C has no Unset: its fields always hold a value.
        PacketError::Missing { field } | PacketError::Unset { field } => {
            (XTCE_PK_MISSING, field, None)
        }
        PacketError::BadSize { field } => (XTCE_PK_BAD_SIZE, field, None),
        PacketError::BadLength { field } => (XTCE_PK_BAD_LENGTH, field, None),
        PacketError::InvalidValue { field } => {
            (XTCE_PK_INVALID_VALUE, field, None)
        }
        PacketError::BadChecksum { field } => {
            (XTCE_PK_BAD_CHECKSUM, field, None)
        }
        PacketError::NoAlgorithm { name } => (XTCE_PK_NO_ALGORITHM, name, None),
        PacketError::Unused { field } => (XTCE_PK_UNUSED, field, None),
        PacketError::NoSpace { field } => (XTCE_PK_NO_SPACE, field, None),
        PacketError::Ambiguous { container } => {
            (XTCE_PK_AMBIGUOUS, container, None)
        }
        PacketError::BadOverlay { container } => {
            (XTCE_PK_BAD_OVERLAY, container, None)
        }
        PacketError::Excluded { field, condition } => {
            (XTCE_PK_EXCLUDED, field, Some(condition))
        }
        PacketError::Unterminated { field } => {
            (XTCE_PK_UNTERMINATED, field, None)
        }
        PacketError::Trailing { container } => {
            (XTCE_PK_TRAILING, container, None)
        }
        PacketError::Undecodable {
            container,
            condition,
        } => (XTCE_PK_UNDECODABLE, container, Some(condition)),
        PacketError::Unformattable { field, reason } => {
            (XTCE_PK_UNFORMATTABLE, field, Some(reason))
        }
        PacketError::Undefined { field, operation } => {
            (XTCE_PK_UNDEFINED, field, Some(operation))
        }
        PacketError::PercentOfZero { field } => {
            (XTCE_PK_PERCENT_OF_ZERO, field, None)
        }
        PacketError::PartWord { field, .. } => (XTCE_PK_PART_WORD, field, None),
        PacketError::OneWay { field } => (XTCE_PK_ONE_WAY, field, None),
        PacketError::Changed {
            field, expected, ..
        } => (XTCE_PK_CHANGED, field, Some(expected)),
        PacketError::ShortArray { field, .. } => {
            (XTCE_PK_SHORT_ARRAY, field, None)
        }
        PacketError::NoValueYet { field, parameter } => {
            (XTCE_PK_NO_VALUE_YET, field, Some(parameter))
        }
        PacketError::InvertFailed {
            stream, algorithm, ..
        } => (XTCE_PK_INVERT_FAILED, stream, Some(algorithm)),
        PacketError::InvertAnswer {
            stream, algorithm, ..
        } => (XTCE_PK_INVERT_ANSWER, stream, Some(algorithm)),
        PacketError::CriterionFailed { algorithm } => {
            (XTCE_PK_CRITERION_FAILED, algorithm, None)
        }
        PacketError::AlarmFailed { field, algorithm } => {
            (XTCE_PK_ALARM_FAILED, field, Some(algorithm))
        }
        PacketError::AlarmLevel {
            field, algorithm, ..
        } => (XTCE_PK_ALARM_LEVEL, field, Some(algorithm)),
        PacketError::ChecksumFailed { field, algorithm } => {
            (XTCE_PK_CHECKSUM_FAILED, field, Some(algorithm))
        }
        PacketError::DecodeFailed { stream, algorithm } => {
            (XTCE_PK_DECODE_FAILED, stream, Some(algorithm))
        }
        PacketError::FrameOutsideLock { stream, state, .. } => {
            (XTCE_PK_FRAME_OUTSIDE_LOCK, stream, Some(state))
        }
        PacketError::BinarySpan { field } => (XTCE_PK_BINARY_SPAN, field, None),
        PacketError::FrameTooLong { stream, .. } => {
            (XTCE_PK_FRAME_TOO_LONG, stream, None)
        }
        // PacketError is non_exhaustive, for crates that may be built
        // with a later tcsxtce, but this bridge is built only with the
        // tcsxtce of its own workspace, whose every kind of error is
        // matched above; the test
        // every_kind_of_packet_error_has_a_c_code fails when a kind is
        // added, so that it is given its code here.
        _ => unreachable!("a PacketError kind this bridge doesn't know: {e}"),
    }
}

/// Records an error of the Rust runtime in a C error, if there is one.
///
/// # Arguments
///
/// * `err` - The C error, or `None` to record nothing.
/// * `e`   - The error.
/// * `f`   - The C caller's name for the field, which [`FIELD`] stands
///           for.
///
/// # Returns
///
/// The error's code.
pub fn record(
    err: Option<&mut xtce_pk_error>,
    e: &PacketError,
    f: Name,
) -> c_int {
    let (code, field, detail) = parts(e);
    if let Some(err) = err {
        err.code = code;
        err.field = c_name(field, f);
        err.detail = detail.and_then(|d| c_name(d, None));
        (err.bits, err.word) = e.numbers();
        set_found(&mut err.found, e.found());
    }
    code
}

/// Gives C the status of something that gives nothing back.
///
/// # Arguments
///
/// * `err`  - Where to record an error, or `None`.
/// * `done` - What the Rust runtime gave.
/// * `f`    - The C caller's name for the field, which [`FIELD`] stands
///            for.
///
/// # Returns
///
/// 0, or the error's code.
pub fn status(
    err: Option<&mut xtce_pk_error>,
    done: tcsxtce::packet::Result<()>,
    f: Name,
) -> c_int {
    match done {
        Ok(()) => XTCE_PK_OK,
        Err(e) => record(err, &e, f),
    }
}

/// Gives C what the Rust runtime gave, through an out parameter.
///
/// # Arguments
///
/// * `err`  - Where to record an error, or `None`.
/// * `got`  - What the Rust runtime gave.
/// * `f`    - The C caller's name for the field, which [`FIELD`] stands
///            for.
/// * `out`  - Filled in with the value, if there is one.
///
/// # Returns
///
/// 0, or the error's code.
pub fn give<T>(
    err: Option<&mut xtce_pk_error>,
    got: tcsxtce::packet::Result<T>,
    f: Name,
    out: &mut T,
) -> c_int {
    match got {
        Ok(v) => {
            *out = v;
            XTCE_PK_OK
        }
        Err(e) => record(err, &e, f),
    }
}

/// Names an error code as every runtime names it.
///
/// # Arguments
///
/// * `code` - An `XTCE_PK_*` error code.
///
/// # Returns
///
/// The kind's name, such as "Truncated", a string constant; "Unknown" if
/// `code` is not an error code.
#[ffi_export]
pub fn xtce_pk_error_kind(code: c_int) -> char_p::Ref<'static> {
    match code {
        XTCE_PK_OK => c!("Ok"),
        XTCE_PK_TRUNCATED => c!("Truncated"),
        XTCE_PK_BAD_POSITION => c!("BadPosition"),
        XTCE_PK_NO_MATCH => c!("NoMatch"),
        XTCE_PK_MISMATCH => c!("Mismatch"),
        XTCE_PK_OUT_OF_RANGE => c!("OutOfRange"),
        XTCE_PK_INVALID_STRING => c!("InvalidString"),
        XTCE_PK_TOO_LONG => c!("TooLong"),
        XTCE_PK_CALIBRATION => c!("Calibration"),
        XTCE_PK_NOT_INVERTIBLE => c!("NotInvertible"),
        XTCE_PK_MISSING => c!("Missing"),
        XTCE_PK_BAD_SIZE => c!("BadSize"),
        XTCE_PK_BAD_LENGTH => c!("BadLength"),
        XTCE_PK_INVALID_VALUE => c!("InvalidValue"),
        XTCE_PK_BAD_CHECKSUM => c!("BadChecksum"),
        XTCE_PK_NO_ALGORITHM => c!("NoAlgorithm"),
        XTCE_PK_UNUSED => c!("Unused"),
        XTCE_PK_NO_SPACE => c!("NoSpace"),
        XTCE_PK_AMBIGUOUS => c!("Ambiguous"),
        XTCE_PK_BAD_OVERLAY => c!("BadOverlay"),
        XTCE_PK_EXCLUDED => c!("Excluded"),
        XTCE_PK_UNTERMINATED => c!("Unterminated"),
        XTCE_PK_TRAILING => c!("Trailing"),
        XTCE_PK_UNDECODABLE => c!("Undecodable"),
        XTCE_PK_UNFORMATTABLE => c!("Unformattable"),
        XTCE_PK_UNDEFINED => c!("Undefined"),
        XTCE_PK_PERCENT_OF_ZERO => c!("PercentOfZero"),
        XTCE_PK_PART_WORD => c!("PartWord"),
        XTCE_PK_ONE_WAY => c!("OneWay"),
        XTCE_PK_CHANGED => c!("Changed"),
        XTCE_PK_SHORT_ARRAY => c!("ShortArray"),
        XTCE_PK_NO_VALUE_YET => c!("NoValueYet"),
        XTCE_PK_INVERT_FAILED => c!("InvertFailed"),
        XTCE_PK_INVERT_ANSWER => c!("InvertAnswer"),
        XTCE_PK_CRITERION_FAILED => c!("CriterionFailed"),
        XTCE_PK_ALARM_FAILED => c!("AlarmFailed"),
        XTCE_PK_ALARM_LEVEL => c!("AlarmLevel"),
        XTCE_PK_CHECKSUM_FAILED => c!("ChecksumFailed"),
        XTCE_PK_DECODE_FAILED => c!("DecodeFailed"),
        XTCE_PK_FRAME_OUTSIDE_LOCK => c!("FrameOutsideLock"),
        XTCE_PK_BINARY_SPAN => c!("BinarySpan"),
        XTCE_PK_FRAME_TOO_LONG => c!("FrameTooLong"),
        _ => c!("Unknown"),
    }
}

/// Makes the Rust runtime's error that a C error describes.
///
/// # Arguments
///
/// * `e` - The C error.
///
/// # Returns
///
/// The error, or `None` for `XTCE_PK_OK` or a code that is no error's.
fn rust_error(e: &xtce_pk_error) -> Option<PacketError> {
    let field = e.field.map_or("", |f| f.to_str());
    Some(match e.code {
        XTCE_PK_TRUNCATED => PacketError::Truncated { field },
        XTCE_PK_BAD_POSITION => PacketError::BadPosition { field },
        XTCE_PK_NO_MATCH => PacketError::NoMatch { container: field },
        XTCE_PK_MISMATCH => PacketError::Mismatch {
            container: field,
            criterion: e.detail.map_or("", |d| d.to_str()),
        },
        XTCE_PK_OUT_OF_RANGE => PacketError::OutOfRange { field },
        XTCE_PK_INVALID_STRING => PacketError::InvalidString { field },
        XTCE_PK_TOO_LONG => PacketError::TooLong { field },
        XTCE_PK_CALIBRATION => PacketError::Calibration { field },
        XTCE_PK_NOT_INVERTIBLE => PacketError::NotInvertible { field },
        XTCE_PK_MISSING => PacketError::Missing { field },
        XTCE_PK_BAD_SIZE => PacketError::BadSize { field },
        XTCE_PK_BAD_LENGTH => PacketError::BadLength { field },
        XTCE_PK_INVALID_VALUE => PacketError::InvalidValue { field },
        XTCE_PK_BAD_CHECKSUM => PacketError::BadChecksum { field },
        XTCE_PK_NO_ALGORITHM => PacketError::NoAlgorithm { name: field },
        XTCE_PK_UNUSED => PacketError::Unused { field },
        XTCE_PK_NO_SPACE => PacketError::NoSpace { field },
        XTCE_PK_AMBIGUOUS => PacketError::Ambiguous { container: field },
        XTCE_PK_BAD_OVERLAY => PacketError::BadOverlay { container: field },
        XTCE_PK_EXCLUDED => PacketError::Excluded {
            field,
            condition: e.detail.map_or("", |d| d.to_str()),
        },
        XTCE_PK_UNTERMINATED => PacketError::Unterminated { field },
        XTCE_PK_TRAILING => PacketError::Trailing { container: field },
        XTCE_PK_UNDECODABLE => PacketError::Undecodable {
            container: field,
            condition: e.detail.map_or("", |d| d.to_str()),
        },
        XTCE_PK_UNFORMATTABLE => PacketError::Unformattable {
            field,
            reason: e.detail.map_or("", |d| d.to_str()),
        },
        XTCE_PK_UNDEFINED => PacketError::Undefined {
            field,
            operation: e.detail.map_or("", |d| d.to_str()),
        },
        XTCE_PK_PERCENT_OF_ZERO => PacketError::PercentOfZero { field },
        XTCE_PK_PART_WORD => PacketError::PartWord {
            field,
            bits: e.bits,
            word: e.word,
        },
        XTCE_PK_ONE_WAY => PacketError::OneWay { field },
        XTCE_PK_CHANGED => PacketError::Changed {
            field,
            expected: e.detail.map_or("", |d| d.to_str()),
            found: packet::Found::shown(found_text(&e.found)),
        },
        XTCE_PK_SHORT_ARRAY => PacketError::ShortArray {
            field,
            index: e.bits,
            size: e.word,
        },
        XTCE_PK_NO_VALUE_YET => PacketError::NoValueYet {
            field,
            parameter: e.detail.map_or("", |d| d.to_str()),
        },
        // A C error holds the numbers as given; an InvertAlgorithm is
        // given 0 or 1 and answers a byte.
        XTCE_PK_INVERT_FAILED => PacketError::InvertFailed {
            stream: field,
            algorithm: e.detail.map_or("", |d| d.to_str()),
            given: u8::try_from(e.bits).unwrap_or(u8::MAX),
        },
        XTCE_PK_INVERT_ANSWER => PacketError::InvertAnswer {
            stream: field,
            algorithm: e.detail.map_or("", |d| d.to_str()),
            given: u8::try_from(e.bits).unwrap_or(u8::MAX),
            answer: u8::try_from(e.word).unwrap_or(u8::MAX),
        },
        XTCE_PK_CRITERION_FAILED => {
            PacketError::CriterionFailed { algorithm: field }
        }
        XTCE_PK_ALARM_FAILED => PacketError::AlarmFailed {
            field,
            algorithm: e.detail.map_or("", |d| d.to_str()),
        },
        // A C alarm function gives a byte.
        XTCE_PK_ALARM_LEVEL => PacketError::AlarmLevel {
            field,
            algorithm: e.detail.map_or("", |d| d.to_str()),
            level: u8::try_from(e.bits).unwrap_or(u8::MAX),
        },
        XTCE_PK_CHECKSUM_FAILED => PacketError::ChecksumFailed {
            field,
            algorithm: e.detail.map_or("", |d| d.to_str()),
        },
        XTCE_PK_DECODE_FAILED => PacketError::DecodeFailed {
            stream: field,
            algorithm: e.detail.map_or("", |d| d.to_str()),
        },
        XTCE_PK_FRAME_OUTSIDE_LOCK => PacketError::FrameOutsideLock {
            stream: field,
            state: e.detail.map_or("", |d| d.to_str()),
            start: e.bits,
        },
        XTCE_PK_BINARY_SPAN => PacketError::BinarySpan { field },
        XTCE_PK_FRAME_TOO_LONG => PacketError::FrameTooLong {
            stream: field,
            max: e.bits,
        },
        _ => return None,
    })
}

/// Writes an error's message into a buffer, as `snprintf` does.
///
/// # Arguments
///
/// * `e`   - The error to describe.
/// * `buf` - Where to write the message, NUL-terminated.
///
/// # Returns
///
/// The message's length, as `snprintf` returns it: more than the
/// buffer's size less one if it was cut short.
#[ffi_export]
pub fn xtce_pk_error_message(
    e: &xtce_pk_error,
    buf: c_slice::Mut<'_, u8>,
) -> c_int {
    let mut t = Text::new(buf.as_slice());
    // Writing to a Text can't fail.
    let _ = match rust_error(e) {
        Some(r) => write!(t, "{r}"),
        None if e.code == XTCE_PK_OK => write!(t, "no error"),
        None => write!(t, "unknown error {}", e.code),
    };
    t.len as c_int
}

/// Records why a stream's synchronizer stopped, if there is a C error to
/// record it in: a fixed frame stream's InvertAlgorithm's answer can't be
/// used, or the bytes complete a frame found outside Lock; or they
/// complete a variable frame stream's frame longer than the largest
/// container it holds.
///
/// # Arguments
///
/// * `err`       - The C error, or `None` to record nothing.
/// * `e`         - Why.
/// * `stream`    - The stream's name, a string constant, or NULL.
/// * `algorithm` - The InvertAlgorithm's name, a string constant, or NULL.
///
/// # Returns
///
/// The error's code: `XTCE_PK_INVERT_FAILED`, `XTCE_PK_INVERT_ANSWER`,
/// `XTCE_PK_FRAME_OUTSIDE_LOCK` or `XTCE_PK_FRAME_TOO_LONG`.
pub fn record_sync(
    err: Option<&mut xtce_pk_error>,
    e: packet::SyncError,
    stream: Name,
    algorithm: Name,
) -> c_int {
    use packet::{SyncError as S, SyncState};
    let (code, detail) = match e {
        S::Failed { .. } => (XTCE_PK_INVERT_FAILED, algorithm),
        S::NotABit { .. } => (XTCE_PK_INVERT_ANSWER, algorithm),
        S::OutsideLock { state, .. } => (
            XTCE_PK_FRAME_OUTSIDE_LOCK,
            Some(match state {
                SyncState::Search => c!("Search"),
                SyncState::Verify => c!("Verify"),
                SyncState::Lock => c!("Lock"),
                SyncState::Check => c!("Check"),
                // As for SyncError below.
                _ => unreachable!("a SyncState this bridge doesn't know"),
            }),
        ),
        S::TooLong { .. } => (XTCE_PK_FRAME_TOO_LONG, None),
        // SyncError is non_exhaustive, for crates that may be built with
        // a later tcsxtce, but this bridge is built only with the tcsxtce
        // of its own workspace, whose every kind is matched above.
        _ => unreachable!("a SyncError this bridge doesn't know: {e:?}"),
    };
    if let Some(err) = err {
        err.code = code;
        err.field = stream;
        err.detail = detail;
        (err.bits, err.word) = e.numbers();
        err.found = [0; XTCE_PK_FOUND_SIZE];
    }
    code
}

/// Records an error and returns its code, for `return xtce_pk_fail(...)`.
///
/// # Arguments
///
/// * `e`      - The error to fill in, or NULL to record nothing.
/// * `code`   - The `XTCE_PK_*` error code.
/// * `field`  - The field or container involved, a string constant.
/// * `detail` - The criterion of a Mismatch, why an Excluded's field is
///              left out, the include condition an Undecodable can't
///              test, why an Unformattable's value can't be shown, or the
///              operation an Undefined applies, a string constant, or
///              NULL.
///
/// # Returns
///
/// `code`.
#[ffi_export]
pub fn xtce_pk_fail(
    e: Option<&mut xtce_pk_error>,
    code: c_int,
    field: Name,
    detail: Name,
) -> c_int {
    if let Some(e) = e {
        e.code = code;
        e.field = field;
        e.detail = detail;
        e.bits = 0;
        e.word = 0;
        e.found = [0; XTCE_PK_FOUND_SIZE];
    }
    code
}

/// Checks, when decoding, that the value a packet holds of a parameter
/// whose ParameterProperties give dataSource `constant` is its current
/// value, its initialValue, by their canonical texts, as C code generated
/// with `--resolve-open constant-changed:runtime-error` does (undefined
/// 176), and records an error if it isn't.
///
/// # Arguments
///
/// * `t`        - The canonical text of the packet's value, written into
///                a buffer with room for more than the expected text and
///                more than `XTCE_PK_FOUND_MAX` bytes; a text cut short
///                is longer than the expected one, and so differs.
/// * `field`    - The parameter's field, a string constant.
/// * `expected` - The canonical text of its initialValue, a string
///                constant.
/// * `e`        - The error to fill in, or NULL to record nothing.
///
/// # Returns
///
/// `XTCE_PK_OK` if the texts are the same, else `XTCE_PK_CHANGED`.
#[ffi_export]
pub fn xtce_pk_constant<'a>(
    t: &'a crate::text::xtce_pk_text<'a>,
    field: Name,
    expected: char_p::Ref<'static>,
    e: Option<&mut xtce_pk_error>,
) -> c_int {
    let held = t.len.min(t.buf.len().saturating_sub(1));
    let bytes = &t.buf[..held];
    // A text cut short may end inside a character: what comes before it.
    let text = match core::str::from_utf8(bytes) {
        Ok(s) => s,
        Err(x) => core::str::from_utf8(&bytes[..x.valid_up_to()]).unwrap_or(""),
    };
    let mut same = packet::SameText::new(expected.to_str());
    // Writing to a SameText never fails.
    let _ = same.write_str(text);
    if held < t.len {
        // The buffer has room for all of the expected text, so a text it
        // couldn't hold is another.
        same.goes_on();
    }
    let Some(found) = same.changed() else {
        return XTCE_PK_OK;
    };
    if let Some(e) = e {
        e.code = XTCE_PK_CHANGED;
        e.field = field;
        e.detail = Some(expected);
        e.bits = 0;
        e.word = 0;
        set_found(&mut e.found, found.as_str());
    }
    XTCE_PK_CHANGED
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_of_packet_error_has_a_c_code() {
        // The kinds parts() gives a code, in PacketError::KINDS's order: a kind
        // added to the runtime must be added to parts() and here.
        const MAPPED: [&str; 42] = [
            "Truncated",
            "BadPosition",
            "NoMatch",
            "Mismatch",
            "OutOfRange",
            "InvalidString",
            "TooLong",
            "Calibration",
            "NotInvertible",
            "Missing",
            "BadSize",
            "BadLength",
            "InvalidValue",
            "BadChecksum",
            "NoAlgorithm",
            "Unused",
            "Unset",
            "NoSpace",
            "Ambiguous",
            "BadOverlay",
            "Excluded",
            "Unterminated",
            "Undecodable",
            "Unformattable",
            "Undefined",
            "PercentOfZero",
            "Trailing",
            "PartWord",
            "OneWay",
            "Changed",
            "ShortArray",
            "NoValueYet",
            "InvertFailed",
            "InvertAnswer",
            "CriterionFailed",
            "AlarmFailed",
            "AlarmLevel",
            "ChecksumFailed",
            "DecodeFailed",
            "FrameOutsideLock",
            "BinarySpan",
            "FrameTooLong",
        ];
        assert_eq!(PacketError::KINDS, MAPPED);
    }

    #[test]
    fn every_output_error_has_the_code_of_its_kind() {
        for e in OutputError::ALL {
            let code = output_error_code(e);
            assert_eq!(xtce_pk_error_kind(code).to_str(), e.kind(), "{e:?}");
        }
    }
}
