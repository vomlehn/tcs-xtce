//! Runtime for packet codecs generated from a mission's XTCE document.
//!
//! `tcs-xtce`, the parser, turns the containers and
//! meta-commands of a mission database into Rust structs that implement
//! [`Packet`].  The
//! generated code reads packets with a [`BitReader`] and writes them with a
//! [`BitWriter`] into a managed [`Buffer`]; this module provides those and
//! the integer, float, string and calibration helpers they call.
//!
//! A [`Codec`] owns one input and one output buffer, preallocated for the
//! largest packet it will see and reused for every packet until the codec is
//! dropped.  A [`Batch`] carries several packets in one buffer, after their
//! length, so a receiver gets them all in two reads.
//!
//! Code generated with `--dynamic-allocations false` uses the
//! fixed-capacity types of [`crate::fixed`] for arrays, strings and binary
//! fields, and the `fixed_*` readers here, so it never allocates.  Encode it
//! with a `Codec` made by [`Codec::for_packet`], whose output buffer never
//! grows, and decode it from a slice with [`Packet::decode`].

#[cfg(feature = "alloc")]
use crate::buffer::Buffer;
pub use crate::fixed::{CapacityError, FixedBytes, FixedString, FixedVec};
pub use crate::flat::algorithm::{ChangeRule, Delta, PercentZero, SpanUse};
use crate::flat::stream::{FlagState, Flags, FrameState, Frames, Invert, Line};
pub use crate::flat::stream::{
    FramesGiven, LongFrames, SyncError, SyncState, SyncStatus,
};
use crate::flat::swap_bytes;
pub use crate::numfmt::{
    format_float, format_int, format_uint, ExponentForm, FractionRounding,
    IntegerOverflow, NegativeBase, NoInteger, Notation, NumberFormat, Radix,
    Symbols, TwosAffixes, UnboundedFraction, ZeroSign,
};
pub use crate::numtext::{
    float_from_text, float_to_text, int_from_text, int_to_text, NUMBER_TEXT_MAX,
};
pub use crate::scan::{
    describe_enum, Label, LabelEntry, ScanError, ScanErrorKind, ScanInt,
    Scanner,
};
use crate::setting::{Rendering, Spelling};
use crate::value::write_double;
#[cfg(feature = "alloc")]
pub use crate::writer::BitWriter;
pub use crate::writer::Stash;
use crate::writer::{Sink, Writer};
#[cfg(feature = "alloc")]
use alloc::{string::String, vec, vec::Vec};
use core::fmt;
#[cfg(feature = "std")]
use std::io::{self, Read, Write};

/// Why a packet could not be decoded or encoded.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum PacketError {
    /// The packet ends before `field` does.
    Truncated { field: &'static str },
    /// A field position falls before the start of the packet, or before
    /// the end of the fields before it.
    BadPosition { field: &'static str },
    /// No container or meta-command in the inheritance tree matches.
    NoMatch { container: &'static str },
    /// The packet does not satisfy a restriction criterion or argument
    /// assignment of the container being decoded or encoded.
    Mismatch {
        container: &'static str,
        criterion: &'static str,
    },
    /// A value is outside its type's valid range or does not fit its
    /// encoding.
    OutOfRange { field: &'static str },
    /// A string is not valid UTF-8 or contains its termination character.
    InvalidString { field: &'static str },
    /// A string or binary value is longer than its encoding allows.
    TooLong { field: &'static str },
    /// The value is outside the range covered by its spline calibrator.
    Calibration { field: &'static str },
    /// The field's engineering value can't be encoded, as that needs its
    /// calibrator inverted, which tcs-xtce doesn't do: it can't be, or
    /// it is a telemetry type's, which `--resolve-open
    /// calibrator-inverse:reject` refuses to invert (undefined 158).
    NotInvertible { field: &'static str },
    /// The document gives `field` a transform algorithm only the other
    /// way: a FromBinaryTransformAlgorithm and no
    /// ToBinaryTransformAlgorithm to encode it, or a
    /// ToBinaryTransformAlgorithm and no FromBinaryTransformAlgorithm to
    /// decode it.
    OneWay { field: &'static str },
    /// An optional field is `None` although its include condition holds.
    Missing { field: &'static str },
    /// The size or count that another field gives `field` is not a whole
    /// number in range, or `field` does not have that size or count; or
    /// the bits that the checksum in `field` covers aren't a whole number
    /// of the octets it takes them in, which no definition of it pads
    /// (undefined 142).
    BadSize { field: &'static str },
    /// The length `field` gives does not match the bytes: a batch's
    /// packets don't fill it.
    BadLength { field: &'static str },
    /// The bits of `field` are not a value of its encoding (a BCD digit
    /// above 9, or a DEC reserved operand).
    InvalidValue { field: &'static str },
    /// The checksum field `field` does not match the data it checks.
    BadChecksum { field: &'static str },
    /// No function is registered for the custom algorithm `name`.
    NoAlgorithm { name: &'static str },
    /// `field` has no value to pack: the run-time codec's store holds
    /// none, and it has no include condition (see `Missing`).
    Unset { field: &'static str },
    /// Bits that no entry occupies, before `field` or at the end of the
    /// packet, aren't zero, with `--resolve-open unused-bits:must-be-zero`.
    Unused { field: &'static str },
    /// The buffer a packet is being written into, which the caller owns
    /// and which never grows, can't hold `field`: only the C interface's
    /// writer, [`crate::flat::FlatWriter`], gives it; or the buffer the
    /// text of `field`'s value is written into by [`crate::numfmt`] is too
    /// small.
    NoSpace { field: &'static str },
    /// The criteria of more than one of the containers or meta-commands
    /// derived from `container` hold, under `--resolve-open
    /// derived-match:runtime-error`.
    Ambiguous { container: &'static str },
    /// In `container`, the containers derived from an abstract one it
    /// includes whose criteria hold, which `--resolve-open
    /// dynamic-match:overlay` lays over one another, disagree: when
    /// encoding, in the bits they give where they overlap; when the
    /// run-time codec decodes, in the values of a parameter they both
    /// hold.
    BadOverlay { container: &'static str },
    /// When encoding, `field` has a value, but it is left out of the
    /// packet, and its value would be lost, under `--resolve-open
    /// excluded-value:runtime-error`: `condition` says why, as an
    /// include condition that doesn't hold, the choice an
    /// IndirectParameterRefEntry made, or the container derived from an
    /// included abstract one that was chosen instead (undefined 97).
    Excluded {
        field: &'static str,
        condition: &'static str,
    },
    /// When decoding, the string `field` holds no terminator within the
    /// bytes it is given, where one must end it: a size another value
    /// gives, under `--resolve-open missing-terminator:runtime-error`
    /// (undefined 102), or a fixed size its terminator always follows,
    /// under `string-size-includes:counted-apart`.
    Unterminated { field: &'static str },
    /// When decoding, an include condition in `container`, `condition`,
    /// compares an argument that decoding doesn't hold where the
    /// condition is: one whose entry comes after it in the command, under
    /// `--resolve-open forward-condition:given-value` (contradictory 79),
    /// or one no entry places, under `--resolve-open
    /// condition-unplaced-argument:argument-value` (undefined 171). Such
    /// a command can be built, from the values a program gives, but not
    /// decoded.
    Undecodable {
        container: &'static str,
        condition: &'static str,
    },
    /// The value of `field` can't be shown as text as its type's
    /// NumberFormat asks, for `reason`: under a `reject` reading of one
    /// of the points of NumberFormat XTCE leaves open, under
    /// `number-format-overflow:value-error`, or at a point tcs-xtce
    /// doesn't support, such as a fraction in a base other than 10 (see
    /// [`crate::numfmt`]).
    Unformattable {
        field: &'static str,
        reason: &'static str,
    },
    /// An operation of a MathOperation that XTCE leaves undefined, such as
    /// `/` by 0, gives the value of `field`, under `--resolve-open
    /// undefined-arithmetic:runtime-error` (undefined 47): `operation`,
    /// one of [`UNDEFINED_OPERATIONS`], says which, and which operand.
    Undefined {
        field: &'static str,
        operation: &'static str,
    },
    /// An alarm monitor can't judge `field`'s ChangeAlarmRanges, whose
    /// change is a percentage of the earlier sample, as that sample is 0,
    /// which has no percentage.
    PercentOfZero { field: &'static str },
    /// When decoding a whole packet, the bytes given go on after the
    /// packet of `container` ends, under `--resolve-open
    /// trailing-data:runtime-error` (undefined 92).
    Trailing { container: &'static str },
    /// The CRC in `field` takes its data in little-endian order, `word`
    /// bits at a time, under `--resolve-open data-reflect:little-endian`,
    /// but the data it covers is `bits` bits long, not a whole number of
    /// such words, and `--resolve-open data-reflect-tail:reject` refuses
    /// the bits left over (incomplete 23).
    PartWord {
        field: &'static str,
        bits: usize,
        word: usize,
    },
    /// When decoding, the value the packet holds of `field`, a parameter
    /// whose ParameterProperties give dataSource `constant`, isn't its
    /// current value, its initialValue, whose canonical text is
    /// `expected`; `found` is the start of the canonical text of the
    /// packet's value. Under `--resolve-open
    /// constant-changed:runtime-error` (undefined 176).
    Changed {
        field: &'static str,
        expected: &'static str,
        found: Found,
    },
    /// When encoding, the array `field`, whose size is known only when the
    /// command is sent, has `size` elements, too few to hold the element
    /// at place `index`, counted from 0, that an ArgumentAssignment gives
    /// a value, under `--resolve-open
    /// assignment-variable-element:refuse-if-short` (undefined 175).
    ShortArray {
        field: &'static str,
        index: usize,
        size: usize,
    },
    /// When decoding or encoding `field`, a condition reads `parameter`
    /// from the current value table, the parameter's last recorded value
    /// (undefined 168), and the table has no value of it yet, under
    /// `--resolve-open no-value-yet-decode:packet-error` (undefined 129).
    /// Only the run-time codec reads the table.
    NoValueYet {
        field: &'static str,
        parameter: &'static str,
    },
    /// When finding the frames of `stream`, its InvertAlgorithm,
    /// `algorithm`, given `given` (a decoded bit under `--resolve-open
    /// invert-target:decoded-bits`, a level of the line under `levels`),
    /// reported that it can't answer: its Rust function gave `None`, its
    /// C function returned false, or its Python function returned None.
    InvertFailed {
        stream: &'static str,
        algorithm: &'static str,
        given: u8,
    },
    /// When finding the frames of `stream`, its InvertAlgorithm,
    /// `algorithm`, given `given`, answered `answer`, which is neither 0
    /// nor 1, and so no bit or level.
    InvertAnswer {
        stream: &'static str,
        algorithm: &'static str,
        given: u8,
        answer: u8,
    },
    /// The custom algorithm `algorithm`, which a criterion uses (a
    /// restriction criterion, an include condition, a ContextMatch or the
    /// like), reported that it can't say whether the criterion holds: its
    /// Rust function gave `None`, its C function returned false, or its
    /// Python function returned None.
    CriterionFailed { algorithm: &'static str },
    /// The custom alarm algorithm `algorithm` of `field` reported that it
    /// can't give an alarm level: its Rust function gave `None`, its C
    /// function returned false, or its Python function returned None.
    AlarmFailed {
        field: &'static str,
        algorithm: &'static str,
    },
    /// The custom alarm algorithm `algorithm` of `field` gave `level`,
    /// which is no alarm level: a level is 0 (normal) to 5 (severe).
    AlarmLevel {
        field: &'static str,
        algorithm: &'static str,
        level: u8,
    },
    /// The custom checksum algorithm `algorithm` of the checksum field
    /// `field` reported that it can't compute the checksum: its Rust
    /// function gave `None`, its C function returned false, or its Python
    /// function returned None.
    ChecksumFailed {
        field: &'static str,
        algorithm: &'static str,
    },
    /// The DecodingAlgorithm `algorithm` of the CustomStream `stream`
    /// reported that it can't decode the bytes it was given: its Rust
    /// function returned false, its C function returned false, or its
    /// Python function returned None.
    DecodeFailed {
        stream: &'static str,
        algorithm: &'static str,
    },
    /// When finding the frames of `stream`, the bytes would complete the
    /// frame starting at bit `start` of the stream, whose sync pattern
    /// was found in `state` (Search, Verify or Check), not in Lock, which
    /// `--resolve-open frames-given:reject` refuses (undefined 188).
    FrameOutsideLock {
        stream: &'static str,
        state: &'static str,
        start: usize,
    },
    /// When finding the frames of the VariableFrameStream `stream`, the
    /// bytes complete a frame between flags of more than `max` bits, the
    /// size of the largest container the stream holds, such as two frames
    /// a corrupted flag joins, which `--resolve-open frame-too-long:reject`
    /// refuses (undefined 193).
    FrameTooLong { stream: &'static str, max: usize },
    /// Binary data whose size another value gives in bits, and which
    /// isn't whole bytes in this packet, is followed by `field`, measured
    /// by `field`'s container, or followed within its own value, which
    /// `--resolve-open binary-span:reject` refuses as the readings of
    /// incomplete 6 lay the packet out differently: `field` names what
    /// follows it, or the data itself.
    BinarySpan { field: &'static str },
}

impl PacketError {
    /// The name of every kind of error, as [`PacketError::kind`] gives
    /// them.
    pub const KINDS: [&'static str; 42] = [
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

    /// Gives the error's name, identical in the Rust, C++ and Python
    /// runtimes.
    ///
    /// # Returns
    ///
    /// The variant's name, such as `"Truncated"`.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Truncated { .. } => "Truncated",
            Self::BadPosition { .. } => "BadPosition",
            Self::NoMatch { .. } => "NoMatch",
            Self::Mismatch { .. } => "Mismatch",
            Self::OutOfRange { .. } => "OutOfRange",
            Self::InvalidString { .. } => "InvalidString",
            Self::TooLong { .. } => "TooLong",
            Self::Calibration { .. } => "Calibration",
            Self::NotInvertible { .. } => "NotInvertible",
            Self::Missing { .. } => "Missing",
            Self::BadSize { .. } => "BadSize",
            Self::BadLength { .. } => "BadLength",
            Self::InvalidValue { .. } => "InvalidValue",
            Self::BadChecksum { .. } => "BadChecksum",
            Self::NoAlgorithm { .. } => "NoAlgorithm",
            Self::Unused { .. } => "Unused",
            Self::Unset { .. } => "Unset",
            Self::NoSpace { .. } => "NoSpace",
            Self::Ambiguous { .. } => "Ambiguous",
            Self::BadOverlay { .. } => "BadOverlay",
            Self::Excluded { .. } => "Excluded",
            Self::Unterminated { .. } => "Unterminated",
            Self::Trailing { .. } => "Trailing",
            Self::Undecodable { .. } => "Undecodable",
            Self::Unformattable { .. } => "Unformattable",
            Self::Undefined { .. } => "Undefined",
            Self::PercentOfZero { .. } => "PercentOfZero",
            Self::PartWord { .. } => "PartWord",
            Self::OneWay { .. } => "OneWay",
            Self::Changed { .. } => "Changed",
            Self::ShortArray { .. } => "ShortArray",
            Self::NoValueYet { .. } => "NoValueYet",
            Self::InvertFailed { .. } => "InvertFailed",
            Self::InvertAnswer { .. } => "InvertAnswer",
            Self::CriterionFailed { .. } => "CriterionFailed",
            Self::AlarmFailed { .. } => "AlarmFailed",
            Self::AlarmLevel { .. } => "AlarmLevel",
            Self::ChecksumFailed { .. } => "ChecksumFailed",
            Self::DecodeFailed { .. } => "DecodeFailed",
            Self::FrameOutsideLock { .. } => "FrameOutsideLock",
            Self::BinarySpan { .. } => "BinarySpan",
            Self::FrameTooLong { .. } => "FrameTooLong",
        }
    }

    /// Makes an error of a kind, the inverse of [`PacketError::kind`],
    /// for an interface that carries an error as its kind alone.
    ///
    /// # Arguments
    ///
    /// * `kind`   - The error's name, as [`PacketError::kind`] gives it.
    /// * `first`  - The field, container or algorithm it is about.
    /// * `second` - The criterion of a `Mismatch`, why an `Excluded`'s
    ///              field is left out, the include condition an
    ///              `Undecodable` can't test, why an `Unformattable`'s
    ///              value can't be shown, the operation an `Undefined`
    ///              applies, the value a `Changed`'s field must have,
    ///              the parameter a `NoValueYet`'s condition reads, the
    ///              InvertAlgorithm of an `InvertFailed` or an
    ///              `InvertAnswer`, the custom algorithm of an
    ///              `AlarmFailed`, an `AlarmLevel` or a `ChecksumFailed`,
    ///              the DecodingAlgorithm of a `DecodeFailed`, or the state
    ///              a `FrameOutsideLock`'s frame was found in; ignored by
    ///              the others.
    ///
    /// # Returns
    ///
    /// The error, or `None` if no error has that name. A `Changed` made
    /// so holds no text of the packet's value, and an `InvertFailed`, an
    /// `InvertAnswer`, an `AlarmLevel`, a `FrameOutsideLock` or a
    /// `FrameTooLong` holds 0 for its numbers.
    pub fn from_kind(
        kind: &str,
        first: &'static str,
        second: &'static str,
    ) -> Option<Self> {
        let field = first;
        Some(match kind {
            "Truncated" => Self::Truncated { field },
            "BadPosition" => Self::BadPosition { field },
            "NoMatch" => Self::NoMatch { container: field },
            "Mismatch" => Self::Mismatch {
                container: field,
                criterion: second,
            },
            "OutOfRange" => Self::OutOfRange { field },
            "InvalidString" => Self::InvalidString { field },
            "TooLong" => Self::TooLong { field },
            "Calibration" => Self::Calibration { field },
            "NotInvertible" => Self::NotInvertible { field },
            "OneWay" => Self::OneWay { field },
            "Missing" => Self::Missing { field },
            "BadSize" => Self::BadSize { field },
            "BadLength" => Self::BadLength { field },
            "InvalidValue" => Self::InvalidValue { field },
            "BadChecksum" => Self::BadChecksum { field },
            "NoAlgorithm" => Self::NoAlgorithm { name: field },
            "Unused" => Self::Unused { field },
            "Unset" => Self::Unset { field },
            "NoSpace" => Self::NoSpace { field },
            "Ambiguous" => Self::Ambiguous { container: field },
            "BadOverlay" => Self::BadOverlay { container: field },
            "Excluded" => Self::Excluded {
                field,
                condition: second,
            },
            "Unterminated" => Self::Unterminated { field },
            "Trailing" => Self::Trailing { container: field },
            "Undecodable" => Self::Undecodable {
                container: field,
                condition: second,
            },
            "Unformattable" => Self::Unformattable {
                field,
                reason: second,
            },
            "Undefined" => Self::Undefined {
                field,
                operation: second,
            },
            "PercentOfZero" => Self::PercentOfZero { field },
            "Changed" => Self::Changed {
                field,
                expected: second,
                found: Found::EMPTY,
            },
            // The kind alone gives no lengths.
            "PartWord" => Self::PartWord {
                field,
                bits: 0,
                word: 0,
            },
            "ShortArray" => Self::ShortArray {
                field,
                index: 0,
                size: 0,
            },
            "NoValueYet" => Self::NoValueYet {
                field,
                parameter: second,
            },
            "InvertFailed" => Self::InvertFailed {
                stream: field,
                algorithm: second,
                given: 0,
            },
            "InvertAnswer" => Self::InvertAnswer {
                stream: field,
                algorithm: second,
                given: 0,
                answer: 0,
            },
            "CriterionFailed" => Self::CriterionFailed { algorithm: field },
            "AlarmFailed" => Self::AlarmFailed {
                field,
                algorithm: second,
            },
            "AlarmLevel" => Self::AlarmLevel {
                field,
                algorithm: second,
                level: 0,
            },
            "ChecksumFailed" => Self::ChecksumFailed {
                field,
                algorithm: second,
            },
            "DecodeFailed" => Self::DecodeFailed {
                stream: field,
                algorithm: second,
            },
            "FrameOutsideLock" => Self::FrameOutsideLock {
                stream: field,
                state: second,
                start: 0,
            },
            "BinarySpan" => Self::BinarySpan { field },
            "FrameTooLong" => Self::FrameTooLong {
                stream: field,
                max: 0,
            },
            _ => return None,
        })
    }
}

impl PacketError {
    /// Gives the names the error's message holds, in the order it holds
    /// them.
    ///
    /// # Returns
    ///
    /// The field, container, stream or algorithm the error is about, and
    /// the criterion of a `Mismatch`, why an `Excluded`'s field is left
    /// out, the include condition an `Undecodable` can't test, why an
    /// `Unformattable`'s value can't be shown, the operation an
    /// `Undefined` applies, the value a `Changed`'s field must have, the
    /// parameter a `NoValueYet`'s condition reads, the InvertAlgorithm
    /// of an `InvertFailed` or an `InvertAnswer`, the custom algorithm of
    /// an `AlarmFailed`, an `AlarmLevel` or a `ChecksumFailed`, the
    /// DecodingAlgorithm of a `DecodeFailed`, or the state a
    /// `FrameOutsideLock`'s frame was found in (empty for every other
    /// error).
    pub fn names(&self) -> (&'static str, &'static str) {
        match *self {
            Self::Changed {
                field, expected, ..
            } => (field, expected),
            Self::Mismatch {
                container,
                criterion,
            } => (container, criterion),
            Self::Excluded { field, condition } => (field, condition),
            Self::NoValueYet { field, parameter } => (field, parameter),
            Self::InvertFailed {
                stream, algorithm, ..
            }
            | Self::InvertAnswer {
                stream, algorithm, ..
            }
            | Self::DecodeFailed { stream, algorithm } => (stream, algorithm),
            Self::AlarmFailed { field, algorithm }
            | Self::AlarmLevel {
                field, algorithm, ..
            }
            | Self::ChecksumFailed { field, algorithm } => (field, algorithm),
            Self::FrameOutsideLock { stream, state, .. } => (stream, state),
            Self::Undecodable {
                container,
                condition,
            } => (container, condition),
            Self::Unformattable { field, reason } => (field, reason),
            Self::Undefined { field, operation } => (field, operation),
            Self::NoMatch { container: n }
            | Self::Ambiguous { container: n }
            | Self::BadOverlay { container: n }
            | Self::Trailing { container: n }
            | Self::NoAlgorithm { name: n }
            | Self::CriterionFailed { algorithm: n }
            | Self::Truncated { field: n }
            | Self::BadPosition { field: n }
            | Self::OutOfRange { field: n }
            | Self::InvalidString { field: n }
            | Self::TooLong { field: n }
            | Self::Unterminated { field: n }
            | Self::Calibration { field: n }
            | Self::NotInvertible { field: n }
            | Self::OneWay { field: n }
            | Self::Missing { field: n }
            | Self::BadSize { field: n }
            | Self::BadLength { field: n }
            | Self::InvalidValue { field: n }
            | Self::BadChecksum { field: n }
            | Self::Unset { field: n }
            | Self::Unused { field: n }
            | Self::NoSpace { field: n }
            | Self::PercentOfZero { field: n }
            | Self::PartWord { field: n, .. }
            | Self::ShortArray { field: n, .. }
            | Self::BinarySpan { field: n }
            | Self::FrameTooLong { stream: n, .. } => (n, ""),
        }
    }

    /// Gives the numbers the error's message holds, in the order it holds
    /// them.
    ///
    /// # Returns
    ///
    /// The bits a `PartWord`'s CRC covers and the bits of each of its
    /// words; the place of a `ShortArray`'s element, counted from 0, and
    /// the elements its array has; the bit or level an `InvertFailed`'s or
    /// an `InvertAnswer`'s InvertAlgorithm was given, and 0 or the
    /// `InvertAnswer`'s answer; the level an `AlarmLevel`'s algorithm
    /// gave, and 0; the bit of the stream a `FrameOutsideLock`'s frame
    /// starts at, and 0; the most bits a `FrameTooLong`'s stream's frame
    /// may have, and 0; 0 and 0 for every other error.
    pub fn numbers(&self) -> (usize, usize) {
        match *self {
            Self::PartWord { bits, word, .. } => (bits, word),
            Self::ShortArray { index, size, .. } => (index, size),
            Self::InvertFailed { given, .. } => (given.into(), 0),
            Self::InvertAnswer { given, answer, .. } => {
                (given.into(), answer.into())
            }
            Self::AlarmLevel { level, .. } => (level.into(), 0),
            Self::FrameOutsideLock { start, .. } => (start, 0),
            Self::FrameTooLong { max, .. } => (max, 0),
            _ => (0, 0),
        }
    }

    /// Gives the text of the value the error found, which its message
    /// holds.
    ///
    /// # Returns
    ///
    /// The start of the canonical text of the value a `Changed`'s packet
    /// holds; empty for every other error.
    pub fn found(&self) -> &str {
        match self {
            Self::Changed { found, .. } => found.as_str(),
            _ => "",
        }
    }
}

/// Writes the message of an error of a kind, about names known only at
/// run time: [`PacketError`]'s own message, for runtimes, such as
/// Python's, whose names aren't `'static`. A setting the message names is
/// named as the `tcs-xtce` program's option, the one the generated code
/// was made with.
///
/// # Arguments
///
/// * `kind`    - The error's name, as [`PacketError::kind`] gives it.
/// * `first`   - The field, container or algorithm it is about.
/// * `second`  - The second name the message holds, as
///               [`PacketError::names`] gives it; ignored where it
///               gives none.
/// * `numbers` - The numbers the message holds, as
///               [`PacketError::numbers`] gives them, but for a
///               `Changed`, the text of the value found, as
///               [`PacketError::found`] gives it, then anything.
/// * `f`       - Where the message is written.
///
/// # Returns
///
/// `None` if no error has that name, else whether writing succeeded.
pub fn write_error_message<W: fmt::Write + ?Sized>(
    kind: &str,
    first: &str,
    second: &str,
    numbers: [&dyn fmt::Display; 2],
    f: &mut W,
) -> Option<fmt::Result> {
    write_error_message_as(
        kind,
        first,
        second,
        numbers,
        Spelling::CommandLine,
        f,
    )
}

/// Writes the message of an error of a kind, as [`write_error_message`]
/// does, naming any setting in a front end's terms: the Rust library's
/// for a codec read at run time, which no `tcs-xtce` option made.
///
/// # Arguments
///
/// * `kind`     - The error's name, as [`PacketError::kind`] gives it.
/// * `first`    - The field, container or algorithm it is about.
/// * `second`   - The second name the message holds, as
///                [`PacketError::names`] gives it; ignored where it
///                gives none.
/// * `numbers`  - The numbers the message holds, as
///                [`PacketError::numbers`] gives them, but for a
///                `Changed`, the text of the value found, as
///                [`PacketError::found`] gives it, then anything.
/// * `spelling` - The front end's terms.
/// * `f`        - Where the message is written.
///
/// # Returns
///
/// `None` if no error has that name, else whether writing succeeded.
pub fn write_error_message_as<W: fmt::Write + ?Sized>(
    kind: &str,
    first: &str,
    second: &str,
    numbers: [&dyn fmt::Display; 2],
    spelling: Spelling,
    f: &mut W,
) -> Option<fmt::Result> {
    use core::fmt::Write as _;
    let n = first;
    let [bits, word] = numbers;
    let f = &mut Rendering { out: f, spelling };
    Some(match kind {
        "Truncated" => write!(f, "packet too short for {n}"),
        // The one kind covers both: a place before the packet's start,
        // and one before the end of the entries before it, which a
        // location that goes back, or values, can give.
        "BadPosition" => write!(
            f,
            "{n} is placed before the start of the packet, or before the \
             end of the entries before it, over bits already read or \
             written: check the values and the location that place it"
        ),
        "NoMatch" => write!(f, "no container derived from {n} matches"),
        "Ambiguous" => write!(
            f,
            "the criteria of more than one container derived from {n} \
             hold, which \u{2}--resolve-open derived-match:runtime-error \
             refuses; \u{1}--resolve-open derived-match:first takes the \
             first"
        ),
        "BadOverlay" => write!(
            f,
            "in {n}, the containers derived from an abstract one it \
             includes whose criteria hold, which \u{2}--resolve-open \
             dynamic-match:overlay lays over one another, disagree, in the \
             bits they give where they overlap or in the values of a \
             parameter they both hold: give their fields values on which \
             they agree"
        ),
        "Mismatch" => write!(f, "{n} requires {second}"),
        "NoValueYet" => write!(
            f,
            "{n} can't be decoded or encoded: a condition reads {second} \
             from the current value table, its last recorded value, and the \
             table has no value of it yet, as no packet has held it and \
             nothing has set it (\u{2}--resolve-open \
             no-value-yet-decode:packet-error, undefined 129): give {second} \
             a value first, or give it an initialValue, or read the \
             condition with \u{1}--resolve-open no-value-yet-decode:false \
             or \u{1}--resolve-open no-value-yet-decode:true"
        ),
        "Excluded" => write!(
            f,
            "{n} has a value, but it is left out of the packet, as \
             {second}, so the value would be lost: give it no value, or see \
             that it is included; \u{1}--resolve-open \
             excluded-value:ignore drops such a value instead"
        ),
        "Undecodable" => write!(
            f,
            "{n} can't be decoded: its include condition {second} compares \
             an argument that decoding doesn't hold where the condition is, \
             one whose entry comes after the condition in the command, \
             under \u{2}--resolve-open forward-condition:given-value, or \
             one no entry places, under \u{2}--resolve-open \
             condition-unplaced-argument:argument-value; each tests the \
             value a program gives when it builds such a command, and \
             can't decode one"
        ),
        "Unformattable" => write!(
            f,
            "the value of {n} can't be shown as text as its type's \
             NumberFormat asks: {second}"
        ),
        "Changed" => {
            let found = bits;
            // The C interface of the run-time codec gives no text of the
            // value found, only where it is kept.
            let mut any = Written(false);
            let _ = write!(any, "{found}");
            let held = if any.0 {
                write!(f, "the packet holds {found} for {n}")
            } else {
                write!(f, "the packet holds another value for {n}")
            };
            held.and_then(|()| {
                write!(
                    f,
                    ", but {n} is held constant: its parameter's \
                     ParameterProperties give dataSource=\"constant\", and \
                     its current value, from the parameter's initialValue, \
                     is {second}: the Green Book calls a constant an \
                     unchanging value, and XTCE doesn't say what a packet \
                     that holds another value of one means (undefined \
                     176), which \
                     \u{2}--resolve-open constant-changed:runtime-error \
                     refuses; check the packet and the parameter's \
                     initialValue, or give \u{1}--resolve-open \
                     constant-changed:update to take the packet's value"
                )
            })
        }
        "Undefined" => write!(
            f,
            "{n} has no value: it is computed with {second}, which XTCE \
             leaves undefined (undefined 47); give it data for which the \
             operation is defined, or change the MathOperation; \
             \u{1}--resolve-open undefined-arithmetic:float-result gives the \
             floating-point result, such as an infinity or NaN, instead"
        ),
        "PercentOfZero" => write!(
            f,
            "the alarm of {n} can't be judged: its ChangeAlarmRanges \
             takes the change as a percentage (changeBasis \
             percentageChange) of the earlier sample, but that sample \
             is 0, which has no percentage under \
             \u{2}--resolve-open percent-change-baseline-zero:error \
             (incomplete 22); give the alarm changeBasis absoluteChange if \
             {n} may be 0, or give \u{1}--resolve-open \
             percent-change-baseline-zero:no-alarm to let such a change \
             raise nothing, or \u{1}--resolve-open \
             percent-change-baseline-zero:infinite to take it as infinite"
        ),
        "OutOfRange" => write!(
            f,
            "value of {n} is outside its valid range, its encoding, its \
             allowed number of characters or its restrictionPattern"
        ),
        "InvalidString" => write!(f, "invalid string in {n}"),
        "TooLong" => write!(f, "{n} is too long for its encoding"),
        "Unterminated" => write!(
            f,
            "{n} is a string that must end with its termination character \
             within the bytes it is given, but none is there: check the \
             packet; where another value gives its size, --resolve-open \
             missing-terminator:fill-allocation takes the string to the end \
             of that size instead"
        ),
        "Trailing" => write!(
            f,
            "the bytes given go on after the packet of {n} ends, which \
             \u{2}--resolve-open trailing-data:runtime-error refuses: give \
             the packet's bytes alone, or decode it with decode_prefix, \
             which gives the bytes it took; \u{1}--resolve-open \
             trailing-data:ignore-trailing ignores the bytes after it"
        ),
        "Calibration" => write!(f, "{n} is outside its calibration range"),
        "NotInvertible" => write!(
            f,
            "the engineering value of {n} can't be packed, as that needs its \
             calibrator inverted, which tcs-xtce doesn't do here (nor, under \
             \u{2}--resolve-open command-calibrator:direct, which inverts a \
             command's calibrator for decoding, can its raw value be \
             decoded). Of a telemetry type's calibrator, XTCE doesn't say \
             whether encoding inverts it (undefined 158): \
             \u{2}--resolve-open calibrator-inverse:reject, the default, \
             refuses to, and \u{1}--resolve-open calibrator-inverse:invert \
             inverts it. Where it is inverted, tcs-xtce inverts a \
             PolynomialCalibrator only of degree 1, a SplineCalibrator only \
             of order 1 whose calibrated values steadily rise or fall, and \
             never a MathOperationCalibrator, as XTCE doesn't say how to \
             invert one (undefined 151; \u{2}--resolve-open \
             math-calibrator-inverse:reject, its only reading so far). To \
             encode it as it is, set its raw value instead, which packing \
             writes unchanged"
        ),
        "OneWay" => write!(
            f,
            "{n} can't be packed, or can't be unpacked, as the document \
             gives it a transform algorithm only the other way: a \
             ToBinaryTransformAlgorithm encodes it and a \
             FromBinaryTransformAlgorithm decodes it, and tcs-xtce doesn't \
             make one from the other; give the document the one it lacks"
        ),
        "Missing" => write!(
            f,
            "{n} has no value, but its include condition requires one"
        ),
        "BadSize" => write!(f, "invalid size or count for {n}"),
        "PartWord" => write!(
            f,
            "the CRC in {n} takes its data in little-endian order, {word} \
             bits at a time (\u{2}--resolve-open data-reflect:little-endian), \
             but the data it covers is {bits} bits long, not a whole number \
             of {word}-bit words, and \u{2}--resolve-open \
             data-reflect-tail:reject refuses the bits left over \
             (incomplete 23): see that the sizes in the packet are right, \
             or take the bits left over with \u{1}--resolve-open \
             data-reflect-tail:pad-front, \u{1}--resolve-open \
             data-reflect-tail:pad-back or \u{1}--resolve-open \
             data-reflect-tail:leave"
        ),
        "ShortArray" => write!(
            f,
            "{n} has {word} element(s), too few to hold its element at place \
             {bits}, counted from 0, which an ArgumentAssignment of the \
             command gives a value (\u{2}--resolve-open \
             assignment-variable-element:refuse-if-short, undefined 175): \
             give {n} enough elements to have one at place {bits}, holding \
             the value assigned"
        ),
        "BadLength" => {
            write!(f, "{n} does not match the length of the packet")
        }
        "InvalidValue" => {
            write!(f, "the bits of {n} are not a value of its encoding")
        }
        "BadChecksum" => write!(f, "{n} does not match the data it checks"),
        "Unset" => write!(f, "{n} has no value: set it before packing"),
        "NoSpace" => write!(f, "output buffer too small for {n}"),
        "Unused" => {
            write!(f, "bits that no entry occupies, at {n}, aren't zero")
        }
        "NoAlgorithm" => {
            write!(f, "no function is registered for the custom algorithm {n}")
        }
        "InvertFailed" => write!(
            f,
            "the frames of stream {n} can't be found: AutoInvert has \
             inverted it, and its InvertAlgorithm {second}, given {bits}, \
             reported that it can't say what that bit or level is once \
             inverted (its function gave no answer); see that the function \
             answers 0 or 1 for each of 0 and 1"
        ),
        "InvertAnswer" => write!(
            f,
            "the frames of stream {n} can't be found: AutoInvert has \
             inverted it, and its InvertAlgorithm {second}, given {bits}, \
             answered {word}, which is no bit or level; its function must \
             answer 0 or 1"
        ),
        "CriterionFailed" => write!(
            f,
            "the criterion that uses the custom algorithm {n} can't be \
             tested: the algorithm reported that it can't say whether the \
             criterion holds (its function gave no answer); see that the \
             function answers for every input it is given"
        ),
        "AlarmFailed" => write!(
            f,
            "the alarm level of {n} can't be found: its custom alarm \
             algorithm {second} reported that it can't give one (its \
             function gave no answer); see that the function gives a level \
             for every input it is given"
        ),
        "AlarmLevel" => write!(
            f,
            "the alarm level of {n} can't be found: its custom alarm \
             algorithm {second} gave {bits}, which is no alarm level; its \
             function must give a level from 0 (normal) to 5 (severe)"
        ),
        "ChecksumFailed" => write!(
            f,
            "the checksum in {n} can't be computed: its custom checksum \
             algorithm {second} reported that it can't compute it (its \
             function gave no answer); see that the function gives a \
             checksum for all the bits it is given"
        ),
        "DecodeFailed" => write!(
            f,
            "the bytes of stream {n} can't be decoded: its \
             DecodingAlgorithm {second} reported that it can't decode the \
             bytes it was given (its function failed); see that the bytes \
             are of the stream, or that the function takes them"
        ),
        "FrameOutsideLock" => write!(
            f,
            "stream {n} found the sync pattern of the frame starting at bit \
             {bits} of the stream in {second}, not in Lock, and these bytes \
             complete that frame; XTCE says only that frames in Lock are \
             good, and \u{2}--resolve-open frames-given:reject refuses a \
             frame found outside Lock (undefined 188), stopping the stream: \
             give \u{1}--resolve-open frames-given:locked-only to leave such \
             frames out, or \u{1}--resolve-open \
             frames-given:from-locking-frame to give also the frame whose \
             pattern takes the stream into Lock"
        ),
        "FrameTooLong" => write!(
            f,
            "stream {n} found a frame between flags of more than {bits} \
             bits, the size of the largest container it holds, as where a \
             corrupted flag joins two frames; XTCE doesn't say what is done \
             with such a frame, and \u{2}--resolve-open frame-too-long:reject \
             refuses it (undefined 193), stopping the stream: see that the \
             stream's flags arrive intact, or give \u{1}--resolve-open \
             frame-too-long:truncate to decode its first {bits} bits"
        ),
        "BinarySpan" => write!(
            f,
            "at {n}, binary data whose size another value gives in bits \
             isn't whole bytes in this packet, and more of the packet \
             follows it or measures it; XTCE doesn't say whether such data \
             occupies only its bits or the whole bytes that hold them, \
             which place what follows differently, and \u{2}--resolve-open \
             binary-span:reject refuses such a packet (incomplete 6): see \
             that the size in the packet is right, or give \u{1}--resolve-open \
             binary-span:exact-bits to take only its bits, or \
             \u{1}--resolve-open binary-span:whole-bytes to take the whole \
             bytes"
        ),
        _ => return None,
    })
}

/// Says whether anything was written, writing nothing anywhere.
struct Written(bool);

impl fmt::Write for Written {
    /// Notes whether `s` holds anything.
    ///
    /// # Arguments
    ///
    /// * `s` - The text written.
    ///
    /// # Returns
    ///
    /// `Ok(())`: writing never fails.
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.0 |= !s.is_empty();
        Ok(())
    }
}

impl PacketError {
    /// Writes the error's message, as its `Display` does, naming any
    /// setting in a front end's terms.
    ///
    /// # Arguments
    ///
    /// * `spelling` - The front end's terms.
    /// * `f`        - Where the message is written.
    ///
    /// # Errors
    ///
    /// Whatever `f` gives.
    pub fn write_as<W: fmt::Write + ?Sized>(
        &self,
        spelling: Spelling,
        f: &mut W,
    ) -> fmt::Result {
        let (first, second) = self.names();
        let (bits, word) = self.numbers();
        // A Changed's message holds the text of the value found where
        // another's holds its first number.
        let found = self.found();
        let numbers: [&dyn fmt::Display; 2] = match self {
            Self::Changed { .. } => [&found, &word],
            _ => [&bits, &word],
        };
        write_error_message_as(self.kind(), first, second, numbers, spelling, f)
            .unwrap_or(Ok(()))
    }
}

impl fmt::Display for PacketError {
    /// Writes the message, naming any setting as the `tcs-xtce` program's
    /// option, which generated code was made with.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_as(Spelling::CommandLine, f)
    }
}

impl core::error::Error for PacketError {}

pub type Result<T> = core::result::Result<T, PacketError>;

#[cfg(feature = "alloc")]
/// A packet type generated from a sequence container or meta-command.
pub trait Packet: Sized {
    /// Qualified XTCE name of the container or meta-command.
    const NAME: &'static str;
    /// Upper bound on the encoded size, used to preallocate buffers.
    const MAX_BYTES: usize;

    /// Whether bytes after the packet are ignored when it is decoded, as
    /// generated code made with `--resolve-open
    /// trailing-data:ignore-trailing` says; otherwise they are refused
    /// (undefined 92).
    const IGNORE_TRAILING: bool = false;

    /// Decodes a packet that starts at the first byte of `data` and, unless
    /// [`Packet::IGNORE_TRAILING`], ends at its last.
    ///
    /// # Arguments
    ///
    /// * `data` - The packet.
    ///
    /// # Returns
    ///
    /// The packet.
    ///
    /// # Errors
    ///
    /// The [`PacketError`] that stopped decoding, or `Trailing` if `data`
    /// goes on after the packet and its bytes aren't ignored.
    fn decode(data: &[u8]) -> Result<Self> {
        let (p, used) = Self::decode_prefix(data)?;
        if used < data.len() && !Self::IGNORE_TRAILING {
            return Err(PacketError::Trailing {
                container: Self::NAME,
            });
        }
        Ok(p)
    }

    /// Decodes a packet that starts at the first byte of `data`.
    ///
    /// # Arguments
    ///
    /// * `data` - The packet, possibly followed by other bytes.
    ///
    /// # Returns
    ///
    /// The packet and the number of bytes it takes.
    ///
    /// # Errors
    ///
    /// The [`PacketError`] that stopped decoding.
    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)>;

    /// Writes the packet with `w`.
    ///
    /// # Arguments
    ///
    /// * `w` - The writer, positioned at the start of the packet.
    ///
    /// # Errors
    ///
    /// The [`PacketError`] that stopped encoding.
    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()>;

    /// Replaces the contents of `buf` with the encoded packet.
    fn encode(&self, buf: &mut Buffer) -> Result<()> {
        let mut w = BitWriter::new(buf);
        self.encode_into(&mut w)
    }

    /// Encodes into a new vector.
    fn to_bytes(&self) -> Result<Vec<u8>> {
        let mut buf = Buffer::with_capacity(Self::MAX_BYTES);
        self.encode(&mut buf)?;
        Ok(buf.as_bytes().to_vec())
    }
}

#[cfg(feature = "alloc")]
/// Owns the managed input and output buffers for one kind of packet.
#[derive(Debug, Clone)]
pub struct Codec {
    input: Buffer,
    output: Buffer,
}

#[cfg(feature = "alloc")]
impl Codec {
    /// Creates a codec with both buffers preallocated.
    ///
    /// # Arguments
    ///
    /// * `capacity` - The bytes to preallocate for each buffer.
    ///
    /// # Returns
    ///
    /// The codec, with both buffers empty.
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            input: Buffer::with_capacity(capacity),
            output: Buffer::with_capacity(capacity),
        }
    }

    /// Creates a codec whose buffers already fit the largest `P`.
    pub fn for_packet<P: Packet>() -> Self {
        Self::with_capacity(P::MAX_BYTES)
    }

    /// Copies `bytes` into the input buffer.
    pub fn load(&mut self, bytes: &[u8]) {
        self.input.load(bytes);
    }

    #[cfg(feature = "std")]
    /// Fills the input buffer from `reader` until end of file.
    pub fn read_from<R: Read>(&mut self, reader: R) -> std::io::Result<usize> {
        self.input.load_from(reader)
    }

    /// The contents of the input buffer.
    pub fn input(&self) -> &[u8] {
        self.input.as_bytes()
    }

    /// Decodes the packet in the input buffer.
    pub fn decode<P: Packet>(&self) -> Result<P> {
        P::decode(self.input.as_bytes())
    }

    /// Encodes `packet` into the output buffer and returns a view of it.
    pub fn encode<P: Packet>(&mut self, packet: &P) -> Result<&[u8]> {
        packet.encode(&mut self.output)?;
        Ok(self.output.as_bytes())
    }

    pub fn input_capacity(&self) -> usize {
        self.input.capacity()
    }

    pub fn output_capacity(&self) -> usize {
        self.output.capacity()
    }
}

/// The bytes of the length that starts a [`Batch`].
pub const BATCH_LENGTH_BYTES: usize = 4;

#[cfg(feature = "std")]
/// Several packets in one buffer: the number of bytes that follow, as a
/// 32-bit big-endian integer, then the packets one after another.
///
/// The length is always sent, so a receiver reads it and then the rest of
/// the batch: two reads however many packets there are and however their
/// sizes vary.  The packets carry no tags, so the receiver decodes them in
/// the order the sender added them, with [`Batch::next_packet`].  A packet
/// with a value that takes the rest of the packet, and no packet length
/// field, takes the rest of the batch, so it must come last.
///
/// The capacity bounds the bytes after the length on both sides: adding a
/// packet that would pass it fails with `TooLong`, and receiving a longer
/// batch fails with `InvalidData`, before the batch is read.
#[derive(Debug, Clone)]
pub struct Batch {
    buf: Buffer,
    scratch: Buffer,
    capacity: usize,
    pos: usize, // the next packet to decode, in bytes from the start
}

#[cfg(feature = "std")]
impl Batch {
    /// Creates an empty batch, preallocated.
    ///
    /// # Arguments
    ///
    /// * `capacity` - The most bytes of packets it holds: at most
    ///                `u32::MAX`, which the batch's length can say.
    ///
    /// # Returns
    ///
    /// The batch, holding only its zero length.
    ///
    /// # Panics
    ///
    /// If `capacity` is more than `u32::MAX`, as `Vec::with_capacity` panics
    /// on a capacity it cannot hold.
    pub fn with_capacity(capacity: usize) -> Self {
        assert!(
            capacity <= u32::MAX as usize,
            "a batch's capacity is at most {} bytes, not {capacity}",
            u32::MAX
        );
        let mut b = Self {
            buf: Buffer::with_capacity(BATCH_LENGTH_BYTES + capacity),
            scratch: Buffer::new(),
            capacity,
            pos: BATCH_LENGTH_BYTES,
        };
        b.clear();
        b
    }

    /// Removes every packet, keeping the allocation.
    pub fn clear(&mut self) {
        self.buf.load(&[0; BATCH_LENGTH_BYTES]);
        self.pos = BATCH_LENGTH_BYTES;
    }

    /// The most bytes of packets the batch holds.
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// Encodes a packet after the packets already in the batch and updates
    /// the batch's length.
    ///
    /// # Arguments
    ///
    /// * `packet` - The packet to add.
    ///
    /// # Errors
    ///
    /// The packet's encoding error, or `TooLong` if the batch would pass
    /// its capacity.  On error the batch is left as it was.
    pub fn push<P: Packet>(&mut self, packet: &P) -> Result<()> {
        packet.encode(&mut self.scratch)?;
        append_packet(
            &mut self.buf,
            self.capacity,
            self.scratch.as_bytes(),
            P::NAME,
        )
    }

    /// Adds an encoded packet after the packets already in the batch and
    /// updates the batch's length: [`Batch::push`] once the packet is
    /// encoded, for packets that are not Rust's own, such as Python's.
    ///
    /// # Arguments
    ///
    /// * `packet` - The packet's bytes.
    /// * `name`   - The packet's name, for errors.
    ///
    /// # Errors
    ///
    /// `TooLong` if the batch would pass its capacity, leaving it as it
    /// was.
    pub fn push_bytes(
        &mut self,
        packet: &[u8],
        name: &'static str,
    ) -> Result<()> {
        append_packet(&mut self.buf, self.capacity, packet, name)
    }

    /// The number of bytes of packets, after the length.
    pub fn len(&self) -> usize {
        self.buf.len() - BATCH_LENGTH_BYTES
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The whole batch, length first, as it is sent.
    pub fn as_bytes(&self) -> &[u8] {
        self.buf.as_bytes()
    }

    /// The packets, after the length.
    pub fn packets(&self) -> &[u8] {
        &self.buf.as_bytes()[BATCH_LENGTH_BYTES..]
    }

    /// Sends the batch with one write.
    pub fn write_to<W: Write>(&self, mut writer: W) -> io::Result<()> {
        writer.write_all(self.as_bytes())
    }

    #[cfg(feature = "std")]
    /// Replaces the batch with one read from a reader: its length, then
    /// that many bytes.  Decoding starts again at the first packet.
    ///
    /// # Arguments
    ///
    /// * `reader` - Where the batch comes from.
    ///
    /// # Errors
    ///
    /// `InvalidData` if the length is above the capacity, `UnexpectedEof`
    /// (leaving the batch empty) if the batch ends early, or any other
    /// error from `reader`.
    pub fn read_from<R: Read>(&mut self, mut reader: R) -> io::Result<()> {
        let mut head = [0; BATCH_LENGTH_BYTES];
        reader.read_exact(&mut head)?;
        let len = self.check_length(head)?;
        self.buf.load(&head);
        self.buf.resize(BATCH_LENGTH_BYTES + len);
        self.pos = BATCH_LENGTH_BYTES;
        let r = reader
            .read_exact(&mut self.buf.as_mut_bytes()[BATCH_LENGTH_BYTES..]);
        if r.is_err() {
            self.clear();
        }
        r
    }

    /// Replaces the batch with a whole batch received at once (a datagram,
    /// say).  Decoding starts again at the first packet.
    ///
    /// # Arguments
    ///
    /// * `bytes` - The batch, length first.
    ///
    /// # Errors
    ///
    /// `InvalidData` unless the length is the number of bytes after it and
    /// at most the capacity.
    pub fn load(&mut self, bytes: &[u8]) -> io::Result<()> {
        let Some(head) = bytes.first_chunk::<BATCH_LENGTH_BYTES>() else {
            return Err(invalid_batch("a batch is shorter than its length"));
        };
        if self.check_length(*head)? != bytes.len() - BATCH_LENGTH_BYTES {
            return Err(invalid_batch(
                "a batch's length does not match its size",
            ));
        }
        self.buf.load(bytes);
        self.pos = BATCH_LENGTH_BYTES;
        Ok(())
    }

    /// Checks the length that starts a batch against the capacity.
    ///
    /// # Arguments
    ///
    /// * `head` - The length's bytes, big endian.
    ///
    /// # Returns
    ///
    /// The length.
    ///
    /// # Errors
    ///
    /// `InvalidData` if the length is above the capacity.
    fn check_length(
        &self,
        head: [u8; BATCH_LENGTH_BYTES],
    ) -> io::Result<usize> {
        let len = u32::from_be_bytes(head) as usize;
        if len > self.capacity {
            return Err(invalid_batch("a batch is longer than its capacity"));
        }
        Ok(len)
    }

    /// Decodes the next packet, which must be a `P`.
    pub fn next_packet<P: Packet>(&mut self) -> Result<P> {
        self.next_with(P::decode_prefix)
    }

    /// Decodes the next packet with a decoder of its own:
    /// [`Batch::next_packet`] for packets that are not Rust's own, such as
    /// Python's.
    ///
    /// # Arguments
    ///
    /// * `decode` - Decodes a packet that starts at the first of the bytes
    ///              it is given, giving the packet and the bytes it takes.
    ///
    /// # Returns
    ///
    /// The packet.
    ///
    /// # Errors
    ///
    /// Whatever `decode` gives; the batch is left where it was.
    pub fn next_with<T, E>(
        &mut self,
        decode: impl FnOnce(&[u8]) -> core::result::Result<(T, usize), E>,
    ) -> core::result::Result<T, E> {
        let (p, used) = decode(&self.buf.as_bytes()[self.pos..])?;
        self.pos = (self.pos + used).min(self.buf.len());
        Ok(p)
    }

    /// The bytes of packets not yet decoded.
    pub fn remaining(&self) -> usize {
        self.buf.len() - self.pos
    }

    /// Checks that every packet in the batch has been decoded.
    ///
    /// # Errors
    ///
    /// `BadLength` if bytes are left over.
    pub fn finish(&self) -> Result<()> {
        if self.remaining() != 0 {
            return Err(PacketError::BadLength { field: "batch" });
        }
        Ok(())
    }
}

#[cfg(feature = "std")]
/// Adds an encoded packet to the end of a batch's buffer and updates the
/// batch's length.
///
/// # Arguments
///
/// * `buf`      - The batch's buffer, its length first.
/// * `capacity` - The most bytes of packets the batch holds.
/// * `packet`   - The packet's bytes.
/// * `name`     - The packet's name, for errors.
///
/// # Errors
///
/// `TooLong` if the batch would pass its capacity, leaving it as it was.
fn append_packet(
    buf: &mut Buffer,
    capacity: usize,
    packet: &[u8],
    name: &'static str,
) -> Result<()> {
    let len = buf.len() - BATCH_LENGTH_BYTES + packet.len();
    if len > capacity {
        return Err(PacketError::TooLong { field: name });
    }
    buf.extend_from_slice(packet);
    buf.as_mut_bytes()[..BATCH_LENGTH_BYTES]
        .copy_from_slice(&(len as u32).to_be_bytes());
    Ok(())
}

#[cfg(feature = "std")]
fn invalid_batch(why: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, why)
}

/// Makes a mask of the low bits of a 64-bit word.
///
/// # Arguments
///
/// * `bits` - How many low bits to set; 64 or more sets them all.
///
/// # Returns
///
/// The mask.
pub fn mask(bits: u32) -> u64 {
    if bits >= 64 {
        u64::MAX
    } else {
        (1u64 << bits) - 1
    }
}

/// Adds a signed offset to a position in bits.
///
/// # Arguments
///
/// * `base`   - The position the offset is from, in bits.
/// * `offset` - The offset in bits, negative to move back.
/// * `field`  - The field's name, for errors.
///
/// # Returns
///
/// The new position.
///
/// # Errors
///
/// `BadPosition` if it is before the packet start.
pub fn position(
    base: usize,
    offset: i64,
    field: &'static str,
) -> Result<usize> {
    let p = base as i64 + offset;
    if p < 0 {
        Err(PacketError::BadPosition { field })
    } else {
        Ok(p as usize)
    }
}

/// Reads big-endian bit fields from a byte slice.
///
/// Every read moves the reader, so reads take `&mut self`; a reader holds
/// no cells, and is Send and Sync, so one may be handed to another thread
/// or looked at from several at once.
#[derive(Debug, Clone)]
pub struct BitReader<'a> {
    /// The packet's bytes.
    data: &'a [u8],
    /// The position of the next read, in bits from the packet's start.
    pos: usize,
    /// The furthest bit read.
    end: usize,
    /// Whether strings and binary data are least significant bit first.
    lsb: bool,
    /// Whether bits no entry occupies must be zero.
    check_unused: bool,
    /// The bits of the packet a read that ran past its end wanted, for
    /// [`BitReader::wanted`].
    wanted: usize,
    /// Where the reads since the last move began: the bits from it to
    /// the position are occupied by entries.
    mark: usize,
    /// Gaps that moves skipped over and no entry has occupied yet, each
    /// its first bit and the bit after its last, checked are zero once
    /// the packet is read, as a later entry may yet fill them; the first
    /// `ngaps` pairs are used.
    gaps: [usize; 2 * MAX_GAPS],
    /// How many pairs of `gaps` are used.
    ngaps: usize,
    /// The bit after the first binary data read under
    /// [`SPAN_REJECT`] whose size isn't whole bytes, or [`NO_SPAN`]:
    /// reading anything from there on refuses the packet.
    open_span: usize,
    /// Whether the reader has moved to a place found from the packet's
    /// end, after which binary data read under [`SPAN_REJECT`] whose size
    /// isn't whole bytes refuses the packet.
    from_end: bool,
}

/// How binary data whose size another value gives in bits, and which
/// isn't whole bytes in a packet, occupies the packet (incomplete 6,
/// `--resolve-open binary-span`): only its bits, the next entry following
/// at once (`binary-span:exact-bits`). The reader's and writer's
/// `binary_span` take it.
pub const SPAN_EXACT: u8 = 0;
/// As [`SPAN_EXACT`]: the whole bytes that hold it, its own bits and then
/// the rest of its last byte, which are bits no entry occupies
/// (`binary-span:whole-bytes`).
pub const SPAN_WHOLE: u8 = 1;
/// As [`SPAN_EXACT`]: only its bits, but the packet is refused with
/// [`PacketError::BinarySpan`] if anything is read or written after
/// them, if its container's size covers it, or if it is placed from the
/// packet's end, where the two readings differ (`binary-span:reject`).
pub const SPAN_REJECT: u8 = 2;
/// As [`SPAN_REJECT`], for data that more of its own value follows, or
/// that is transformed, where the readings always differ: such data
/// refuses the packet at once.
pub const SPAN_REJECT_NOW: u8 = 3;
/// The `open_span` of a reader or writer that has read or written no
/// binary data under [`SPAN_REJECT`] that isn't whole bytes.
pub const NO_SPAN: usize = usize::MAX;

/// The most gaps that wait to be checked, which a [`BitReader`] keeps
/// without allocating: a gap skipped over when as many wait is checked at
/// once, before a later entry may fill it.
pub const MAX_GAPS: usize = 8;

/// Where a [`BitReader`] is in its packet and how it reads, apart from
/// the packet's bytes: what [`BitReader::state`] gives and
/// [`BitReader::resume`] takes, so that a reader whose bytes are kept
/// elsewhere, such as Python's or C's, can be made again for each call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReaderState {
    /// The position, in bits from the packet's start.
    pub pos: usize,
    /// The furthest bit read.
    pub end: usize,
    /// Whether strings and binary data are least significant bit first.
    pub lsb: bool,
    /// Whether bits no entry occupies must be zero.
    pub check_unused: bool,
    /// The bits of the packet a read that ran past its end wanted.
    pub wanted: usize,
    /// Where the reads since the last move began.
    pub mark: usize,
    /// Gaps waiting to be checked, as pairs of their first bit and the
    /// bit after their last; the first `ngaps` pairs are used.
    pub gaps: [usize; 2 * MAX_GAPS],
    /// How many pairs of `gaps` are used.
    pub ngaps: usize,
    /// The bit after the first binary data read under [`SPAN_REJECT`]
    /// whose size isn't whole bytes, or [`NO_SPAN`].
    pub open_span: usize,
    /// Whether the reader has moved to a place found from the packet's
    /// end.
    pub from_end: bool,
}

impl Default for ReaderState {
    /// Gives the state of a new reader, as [`BitReader::new`] makes one.
    ///
    /// # Returns
    ///
    /// The state: at bit 0, nothing read.
    fn default() -> Self {
        BitReader::new(&[]).state()
    }
}

impl<'a> BitReader<'a> {
    /// Makes a reader again where another left off.
    ///
    /// # Arguments
    ///
    /// * `data`  - The packet's bytes, as [`BitReader::data`] gave them.
    /// * `state` - Where the reader was, as [`BitReader::state`] gave it.
    ///
    /// # Returns
    ///
    /// The reader.
    pub fn resume(data: &'a [u8], state: ReaderState) -> Self {
        Self {
            data,
            pos: state.pos,
            end: state.end,
            lsb: state.lsb,
            check_unused: state.check_unused,
            wanted: state.wanted,
            mark: state.mark,
            gaps: state.gaps,
            ngaps: state.ngaps.min(MAX_GAPS),
            open_span: state.open_span,
            from_end: state.from_end,
        }
    }

    /// Gives where the reader is, for [`BitReader::resume`].
    ///
    /// # Returns
    ///
    /// The state.
    pub fn state(&self) -> ReaderState {
        ReaderState {
            pos: self.pos,
            end: self.end,
            lsb: self.lsb,
            check_unused: self.check_unused,
            wanted: self.wanted,
            mark: self.mark,
            gaps: self.gaps,
            ngaps: self.ngaps,
            open_span: self.open_span,
            from_end: self.from_end,
        }
    }

    /// Gives the packet's bytes: all those the reader was given.
    ///
    /// # Returns
    ///
    /// The bytes.
    pub fn data(&self) -> &'a [u8] {
        self.data
    }

    /// Creates a reader at the start of a packet.
    ///
    /// # Arguments
    ///
    /// * `data` - The packet's bytes.
    ///
    /// # Returns
    ///
    /// The reader, positioned at bit 0, most significant bit first.
    pub fn new(data: &'a [u8]) -> Self {
        Self {
            data,
            pos: 0,
            end: 0,
            lsb: false,
            check_unused: false,
            wanted: 0,
            mark: 0,
            gaps: [0; 2 * MAX_GAPS],
            ngaps: 0,
            open_span: NO_SPAN,
            from_end: false,
        }
    }

    /// Gives how many bytes the packet needed when a read ran past its
    /// end (failing with `Truncated`): at least that many, as later reads
    /// may need more.
    ///
    /// # Returns
    ///
    /// The bytes, or 0 if no read ran past the end.
    pub fn wanted(&self) -> usize {
        self.wanted.div_ceil(8)
    }

    /// Notes that a read wanted the packet to have a number of bits.
    ///
    /// # Arguments
    ///
    /// * `bits` - The bits, from the packet's start.
    fn want(&mut self, bits: usize) {
        self.wanted = self.wanted.max(bits);
    }

    /// Checks the bits that no entry occupies, for `--resolve-open
    /// unused-bits:must-be-zero`: padding, gaps that locations leave, and the
    /// bits after the last entry in its byte must be zero.
    ///
    /// # Arguments
    ///
    /// * `check` - Whether to check them.
    pub fn set_check_unused(&mut self, check: bool) {
        self.check_unused = check;
    }

    /// Checks that bits no entry occupies are zero, when asked to.
    ///
    /// # Arguments
    ///
    /// * `from`  - The first of them, in bits.
    /// * `to`    - The bit after the last of them.
    /// * `field` - What they are before, for errors.
    ///
    /// # Errors
    ///
    /// `Unused` if one is not zero.
    pub fn unused(
        &self,
        from: usize,
        to: usize,
        field: &'static str,
    ) -> Result<()> {
        if !self.check_unused {
            return Ok(());
        }
        for k in from..to.min(self.data.len() * 8) {
            if (self.data[k / 8] >> (7 - k % 8)) & 1 != 0 {
                return Err(PacketError::Unused { field });
            }
        }
        Ok(())
    }

    /// Takes the bits from the mark to the position, which entries have
    /// read, out of the gaps waiting to be checked.
    ///
    /// # Arguments
    ///
    /// * `gaps`  - The gaps, as pairs; the first `n` are used.
    /// * `n`     - How many are used, updated.
    /// * `a`     - The first bit read.
    /// * `b`     - The bit after the last read.
    ///
    /// # Returns
    ///
    /// The part of a gap split in two that found no room among them, to
    /// be checked at once, if any.
    fn occupy(
        gaps: &mut [usize; 2 * MAX_GAPS],
        n: &mut usize,
        a: usize,
        b: usize,
    ) -> Option<(usize, usize)> {
        let mut spill = None;
        let mut i = 0;
        while a < b && i < *n {
            let (g0, g1) = (gaps[2 * i], gaps[2 * i + 1]);
            if b <= g0 || g1 <= a {
                i += 1;
                continue;
            }
            // What is left of the gap before and after the bits read.
            let before = (g0 < a).then_some((g0, a));
            let after = (b < g1).then_some((b, g1));
            match (before, after) {
                (Some(x), Some(y)) => {
                    (gaps[2 * i], gaps[2 * i + 1]) = x;
                    if *n < MAX_GAPS {
                        (gaps[2 * *n], gaps[2 * *n + 1]) = y;
                        *n += 1;
                    } else {
                        spill = Some(y);
                    }
                    i += 1;
                }
                (Some(x), None) | (None, Some(x)) => {
                    (gaps[2 * i], gaps[2 * i + 1]) = x;
                    i += 1;
                }
                (None, None) => {
                    *n -= 1;
                    gaps[2 * i] = gaps[2 * *n];
                    gaps[2 * i + 1] = gaps[2 * *n + 1];
                }
            }
        }
        spill
    }

    /// Moves to a position, keeping the bits skipped over past the
    /// furthest read as a gap to check once the packet is read, when
    /// asked to check them, since a later entry may occupy them.
    ///
    /// # Arguments
    ///
    /// * `p`     - The new position.
    /// * `field` - The entry's name, for errors.
    ///
    /// # Errors
    ///
    /// `Unused` if bits checked at once, for want of room to keep them,
    /// aren't zero.
    fn move_to(&mut self, p: usize, field: &'static str) -> Result<()> {
        if self.check_unused {
            let (mark, pos) = (self.mark, self.pos);
            if let Some((a, b)) =
                Self::occupy(&mut self.gaps, &mut self.ngaps, mark, pos)
            {
                self.unused(a, b, field)?;
            }
            let from = self.end.max(self.pos);
            if from < p {
                if self.ngaps < MAX_GAPS {
                    self.gaps[2 * self.ngaps] = from;
                    self.gaps[2 * self.ngaps + 1] = p;
                    self.ngaps += 1;
                } else {
                    self.unused(from, p, field)?;
                }
            }
        }
        self.pos = p;
        self.mark = p;
        self.end = self.end.max(p);
        Ok(())
    }

    /// The bytes of the packet read so far, as [`BitReader::used`] gives,
    /// after checking, when asked to, that the bits no entry occupies are
    /// zero: the gaps that moves skipped over and no entry filled
    /// afterwards, whatever the order of the entries, and the bits after
    /// the last entry in its byte.
    ///
    /// # Arguments
    ///
    /// * `field` - The packet's name, for errors.
    ///
    /// # Returns
    ///
    /// The bytes.
    ///
    /// # Errors
    ///
    /// `Unused` if one of those bits is not zero.
    pub fn used_checked(&self, field: &'static str) -> Result<usize> {
        self.checked_end(field, false)
    }

    /// The bytes of the packet read so far, as [`BitReader::used_checked`]
    /// gives them, for a packet whose last byte, where it isn't whole,
    /// holds a value read by [`BitReader::le_yamcs`], which fills each
    /// byte from its least significant bit: the bits after the last entry
    /// in that byte are then its most significant ones, and they are the
    /// ones checked, when asked to, are zero.
    ///
    /// # Arguments
    ///
    /// * `field` - The packet's name, for errors.
    ///
    /// # Returns
    ///
    /// The bytes.
    ///
    /// # Errors
    ///
    /// `Unused` if one of those bits is not zero.
    pub fn used_checked_fill(&self, field: &'static str) -> Result<usize> {
        self.checked_end(field, true)
    }

    /// Does the work of [`BitReader::used_checked`] and
    /// [`BitReader::used_checked_fill`].
    ///
    /// # Arguments
    ///
    /// * `field` - The packet's name, for errors.
    /// * `fill`  - Whether the last byte, where it isn't whole, is filled
    ///             from its least significant bit.
    ///
    /// # Returns
    ///
    /// The bytes.
    ///
    /// # Errors
    ///
    /// `Unused` if one of the bits checked is not zero.
    fn checked_end(&self, field: &'static str, fill: bool) -> Result<usize> {
        if self.check_unused {
            let (mut gaps, mut n) = (self.gaps, self.ngaps.min(MAX_GAPS));
            if let Some((a, b)) =
                Self::occupy(&mut gaps, &mut n, self.mark, self.pos)
            {
                self.unused(a, b, field)?;
            }
            for i in 0..n {
                self.unused(gaps[2 * i], gaps[2 * i + 1], field)?;
            }
        }
        let tail = self.end.div_ceil(8) * 8;
        if !fill {
            self.unused(self.end, tail, field)?;
        } else if self.check_unused && self.end < tail {
            // Bit k of a filled byte is bit k % 8 counted from its least
            // significant end, as `le_yamcs` reads it, so the bits after
            // the last entry are the byte's most significant ones.
            let byte = self.data.get(self.end / 8).copied().unwrap_or(0);
            if byte >> (self.end % 8) != 0 {
                return Err(PacketError::Unused { field });
            }
        }
        Ok(self.used())
    }

    /// Current position in bits from the start of the packet.
    pub fn position(&self) -> usize {
        self.pos
    }

    /// The bytes of the packet read so far, up to the furthest bit read.
    pub fn used(&self) -> usize {
        self.end.div_ceil(8)
    }

    /// Moves to `offset` bits from `start`.  Bits skipped over count as
    /// part of the packet, as the writer fills them.
    ///
    /// # Arguments
    ///
    /// * `start`  - The position the offset is from, in bits.
    /// * `offset` - The offset in bits, negative to move back.
    /// * `field`  - The entry's name, for errors.
    ///
    /// # Errors
    ///
    /// `BadPosition` if the new position is before the packet start.
    /// Bits skipped over are checked, when
    /// [`BitReader::set_check_unused`] asks, by
    /// [`BitReader::used_checked`] once the packet is read, unless an
    /// entry occupies them by then; `Unused` if more than [`MAX_GAPS`]
    /// wait and those checked at once aren't zero.
    pub fn seek(
        &mut self,
        start: usize,
        offset: i64,
        field: &'static str,
    ) -> Result<()> {
        let p = position(start, offset, field)?;
        self.move_to(p, field)
    }

    /// Moves to `offset` bits from `start`, as [`BitReader::seek`], but not
    /// back past the current position: for an entry located from the end
    /// of a container whose size another value gives, which must not
    /// overlap the entries before it.
    ///
    /// # Arguments
    ///
    /// * `start`  - The position the offset is from, in bits.
    /// * `offset` - The offset in bits, negative to move back.
    /// * `field`  - The entry's name, for errors.
    ///
    /// # Errors
    ///
    /// `BadPosition` if the new position is before the packet start or the
    /// current position.
    pub fn seek_ahead(
        &mut self,
        start: usize,
        offset: i64,
        field: &'static str,
    ) -> Result<()> {
        let p = position(start, offset, field)?;
        if p < self.pos {
            return Err(PacketError::BadPosition { field });
        }
        self.move_to(p, field)
    }

    /// Moves to a position before the end of the packet, which must not be
    /// before the current position.
    ///
    /// # Arguments
    ///
    /// * `back`  - How many bits before the end of the packet.
    /// * `field` - The entry's name, for errors.
    ///
    /// # Errors
    ///
    /// `BadPosition` if the position is before the packet start or the
    /// current position.
    pub fn seek_end(&mut self, back: usize, field: &'static str) -> Result<()> {
        self.from_end = true;
        match (self.data.len() * 8).checked_sub(back) {
            Some(p) if p >= self.pos => self.move_to(p, field),
            _ => Err(PacketError::BadPosition { field }),
        }
    }

    /// Moves to a position before the end of the packet, which may be
    /// before the current position, so that bits already read are read
    /// again: for an entry located from the end of a packet whose size
    /// varies, under the reading that lets entries overlap.
    ///
    /// # Arguments
    ///
    /// * `back`  - How many bits before the end of the packet.
    /// * `field` - The entry's name, for errors.
    ///
    /// # Errors
    ///
    /// `BadPosition` if the position is before the packet start.
    pub fn seek_end_back(
        &mut self,
        back: usize,
        field: &'static str,
    ) -> Result<()> {
        self.from_end = true;
        match (self.data.len() * 8).checked_sub(back) {
            Some(p) => self.move_to(p, field),
            None => Err(PacketError::BadPosition { field }),
        }
    }

    /// Moves `offset` bits from the current position.
    ///
    /// # Arguments
    ///
    /// * `offset` - The bits to move, negative to move back.
    /// * `field`  - The entry's name, for errors.
    ///
    /// # Errors
    ///
    /// `BadPosition` if the new position is before the packet start.
    pub fn skip(&mut self, offset: i64, field: &'static str) -> Result<()> {
        self.seek(self.pos, offset, field)
    }

    /// Checks that the packet has enough bits left after the position,
    /// and that they may be read.
    ///
    /// # Arguments
    ///
    /// * `bits`  - The bits about to be read.
    /// * `field` - The field's name, for errors.
    ///
    /// # Errors
    ///
    /// `Truncated` if the packet ends first; `BinarySpan` if any bits are
    /// read past the end of binary data read under
    /// [`SPAN_REJECT`] that isn't whole bytes (see
    /// [`BitReader::binary_span`]).
    pub fn need(&mut self, bits: usize, field: &'static str) -> Result<()> {
        if self.pos.saturating_add(bits) > self.open_span {
            return Err(PacketError::BinarySpan { field });
        }
        // Even no bits are past the end once the position is, as the C
        // runtime has it.
        if self.pos > self.data.len() * 8
            || bits > self.data.len() * 8 - self.pos
        {
            self.want(self.pos.saturating_add(bits));
            Err(PacketError::Truncated { field })
        } else {
            Ok(())
        }
    }

    /// Reads an unsigned big-endian field of up to 64 bits.
    ///
    /// # Arguments
    ///
    /// * `bits`  - The field's size in bits, 1 to 64.
    /// * `field` - The field's name, for errors.
    ///
    /// # Returns
    ///
    /// The field's value.
    ///
    /// # Errors
    ///
    /// `Truncated` if the packet ends first.
    pub fn be(&mut self, bits: u32, field: &'static str) -> Result<u64> {
        self.need(bits as usize, field)?;
        let mut v = 0u64;
        let mut left = bits;
        while left > 0 {
            let byte = self.data[self.pos / 8];
            let avail = 8 - (self.pos % 8) as u32;
            let take = avail.min(left);
            let chunk = (byte >> (avail - take)) as u64 & mask(take);
            v = (v << take) | chunk;
            self.pos += take as usize;
            left -= take;
        }
        self.end = self.end.max(self.pos);
        Ok(v)
    }

    /// Reads a little-endian field as Yamcs lays one out, for
    /// `--match-implementation partial-byte-order:yamcs` and `--resolve-open
    /// partial-byte-order:lsb-first-fill`: bit `i` of the value is bit
    /// `p + i` of the packet counted from the least significant end of each
    /// byte, as C bit fields are on a little-endian machine.
    ///
    /// # Arguments
    ///
    /// * `bits`  - The field's size in bits, 1 to 64.
    /// * `field` - The field's name, for errors.
    ///
    /// # Returns
    ///
    /// The field's value.
    ///
    /// # Errors
    ///
    /// `Truncated` if the packet ends first.
    pub fn le_yamcs(&mut self, bits: u32, field: &'static str) -> Result<u64> {
        self.need(bits as usize, field)?;
        let mut v = 0u64;
        for i in 0..bits as usize {
            let k = self.pos + i;
            v |= u64::from((self.data[k / 8] >> (k % 8)) & 1) << i;
        }
        self.pos += bits as usize;
        self.end = self.end.max(self.pos);
        Ok(v)
    }

    /// Reads a little-endian field as space_packet_parser reads one, for
    /// `--resolve-open partial-byte-order:padded-bytes-reversed`: the field as
    /// a big-endian bit string, then its bytes, padded to whole bytes,
    /// reversed.
    ///
    /// # Arguments
    ///
    /// * `bits`  - The field's size in bits, 1 to 64.
    /// * `field` - The field's name, for errors.
    ///
    /// # Returns
    ///
    /// The field's value, which may need more than `bits` bits.
    ///
    /// # Errors
    ///
    /// `Truncated` if the packet ends first.
    pub fn le_spp(&mut self, bits: u32, field: &'static str) -> Result<u64> {
        // Up to 64 bits, the value fits in 64.
        Ok(self.le_spp_wide(bits, field)? as u64)
    }

    /// Reads a little-endian field of up to 128 bits, tcs-xtce's limit, as
    /// space_packet_parser reads one, as [`BitReader::le_spp`] does one of
    /// up to 64.
    ///
    /// # Arguments
    ///
    /// * `bits`  - The field's size in bits, 1 to 128.
    /// * `field` - The field's name, for errors.
    ///
    /// # Returns
    ///
    /// The field's value, which may need more than `bits` bits.
    ///
    /// # Errors
    ///
    /// `Truncated` if the packet ends first, and `BadSize` for more than
    /// 128 bits.
    pub fn le_spp_wide(
        &mut self,
        bits: u32,
        field: &'static str,
    ) -> Result<u128> {
        let v = self.wide(bits, false, ByteOrder::Big, field)?;
        Ok(swap_bytes_padded_wide(v, bits))
    }

    /// Reads an unsigned little-endian field of whole bytes, up to 64
    /// bits.
    ///
    /// # Arguments
    ///
    /// * `bits`  - The field's size in bits, 8 to 64, a multiple of 8.
    /// * `field` - The field's name, for errors.
    ///
    /// # Returns
    ///
    /// The field's value.
    ///
    /// # Errors
    ///
    /// `Truncated` if the packet ends first.
    pub fn le(&mut self, bits: u32, field: &'static str) -> Result<u64> {
        self.be_or_le(bits, true, field)
    }

    /// Reads an unsigned field, big endian, or little endian (whole bytes
    /// only) when `le`.
    ///
    /// # Arguments
    ///
    /// * `bits`  - The field's size in bits, 1 to 64.
    /// * `le`    - Whether the field is little endian.
    /// * `field` - The field's name, for errors.
    ///
    /// # Returns
    ///
    /// The field's value.
    ///
    /// # Errors
    ///
    /// `Truncated` if the packet ends first.
    pub fn be_or_le(
        &mut self,
        bits: u32,
        le: bool,
        field: &'static str,
    ) -> Result<u64> {
        let v = self.be(bits, field)?;
        Ok(if le { swap_bytes(v, bits) } else { v })
    }

    /// Reads an unsigned field of up to 128 bits in any bit and byte order.
    ///
    /// The field's bits are taken in groups of 8 (the last may be shorter),
    /// numbered as CCSDS numbers them: from the most significant bit of each
    /// byte, the first bit sent first.  Within a group, `lsb` false makes the
    /// group's first bit its most significant, and `lsb` true its least
    /// significant.  `order` combines the groups.
    ///
    /// # Arguments
    ///
    /// * `bits`  - The field's size in bits, 1 to 128.
    /// * `lsb`   - Whether each group's first bit is its least
    ///             significant.
    /// * `order` - The order in which the groups combine.
    /// * `field` - The field's name, for errors.
    ///
    /// # Returns
    ///
    /// The field's value.
    ///
    /// # Errors
    ///
    /// `Truncated` if the packet ends first.
    pub fn ordered(
        &mut self,
        bits: u32,
        lsb: bool,
        order: ByteOrder,
        field: &'static str,
    ) -> Result<u128> {
        self.need(bits as usize, field)?;
        let mut groups = [(0u8, 0u32); 16];
        let mut q = self.pos;
        let mut left = bits;
        let mut k = 0;
        while left > 0 {
            let n = left.min(8);
            let mut g = 0u8;
            for i in 0..n as usize {
                let byte = self.data[(q + i) / 8];
                if lsb {
                    g |= ((byte >> (7 - (q + i) % 8)) & 1) << i;
                } else {
                    g = (g << 1) | ((byte >> (7 - (q + i) % 8)) & 1);
                }
            }
            groups[k] = (g, n);
            k += 1;
            q += n as usize;
            left -= n;
        }
        self.pos = q;
        self.end = self.end.max(q);
        Ok(combine(&groups[..k], order))
    }

    /// Reads an unsigned field of up to 128 bits, tcs-xtce's limit, in the
    /// bit and byte order that [`BitReader::ordered`] reads.
    ///
    /// # Arguments
    ///
    /// * `bits`  - The field's size in bits, at most 128.
    /// * `lsb`   - Whether each group's first bit is its least
    ///             significant.
    /// * `order` - The order in which the 8-bit groups combine.
    /// * `field` - The field's name, for errors.
    ///
    /// # Returns
    ///
    /// The field's value.
    ///
    /// # Errors
    ///
    /// `Truncated` if the packet ends first, and `BadSize` for more than
    /// 128 bits.
    pub fn wide(
        &mut self,
        bits: u32,
        lsb: bool,
        order: ByteOrder,
        field: &'static str,
    ) -> Result<u128> {
        if bits > MAX_INT_BITS {
            return Err(PacketError::BadSize { field });
        }
        let mut out = [0u8; 16];
        self.wide_into(bits, lsb, order, &mut out, field)?;
        Ok(u128::from_le_bytes(out))
    }

    /// Reads an unsigned field of any size into little-endian bytes, as
    /// [`BitReader::wide`] reads one into an integer.
    ///
    /// # Arguments
    ///
    /// * `bits`  - The field's size in bits, at most `8 * out.len()`.
    /// * `lsb`   - Whether each group's first bit is its least
    ///             significant.
    /// * `order` - The order in which the 8-bit groups combine.
    /// * `out`   - Filled in with the field's value, least significant
    ///             byte first.
    /// * `field` - The field's name, for errors.
    ///
    /// # Errors
    ///
    /// `Truncated` if the packet ends first, leaving `out` as it was.
    pub fn wide_into(
        &mut self,
        bits: u32,
        lsb: bool,
        order: ByteOrder,
        out: &mut [u8],
        field: &'static str,
    ) -> Result<()> {
        self.need(bits as usize, field)?;
        out.fill(0);
        let (mut q, mut done, mut j) = (self.pos, 0, 0);
        while done < bits {
            let n = (bits - done).min(8);
            let at = group_shift(bits, done, n, j, order);
            for i in 0..n as usize {
                let bit = (self.data[(q + i) / 8] >> (7 - (q + i) % 8)) & 1;
                // The group's first bit is its least significant when lsb.
                let k = at + if lsb { i as u32 } else { n - 1 - i as u32 };
                out[k as usize / 8] |= bit << (k % 8);
            }
            q += n as usize;
            done += n;
            j += 1;
        }
        self.pos = q;
        self.end = self.end.max(q);
        Ok(())
    }

    /// The end of the packet in bits: the end of the last byte read.
    pub fn packet_end(&self) -> usize {
        self.end.div_ceil(8) * 8
    }

    /// The checksum `spec` of the bits from `start` to `end`.
    pub fn checksum(
        &self,
        spec: &Checksum,
        start: usize,
        end: usize,
        field: &'static str,
    ) -> Result<u64> {
        checksum(spec, self.data, start, end, field)
    }

    /// The checksum `spec` of the bits from `start` to `end` less those
    /// from `skip` for `skip_bits`, as [`checksum_skip`] gives it.
    ///
    /// # Arguments
    ///
    /// * `spec`      - The algorithm.
    /// * `start`     - The first bit it covers.
    /// * `end`       - The bit after the last.
    /// * `skip`      - The first bit of the hole, such as the field's.
    /// * `skip_bits` - The bits of the hole.
    /// * `field`     - The checksum field's name, for errors.
    ///
    /// # Returns
    ///
    /// The checksum.
    ///
    /// # Errors
    ///
    /// As [`checksum_skip`].
    pub fn checksum_skip(
        &self,
        spec: &Checksum,
        start: usize,
        end: usize,
        skip: usize,
        skip_bits: usize,
        field: &'static str,
    ) -> Result<u64> {
        checksum_skip(spec, self.data, start, end, skip, skip_bits, field)
    }

    /// The custom checksum `f` of the bits from `start` to `end`, as
    /// [`BitReader::checksum`] gives a [`Checksum::Custom`], for any
    /// function or closure, such as one that gives an algorithm its
    /// inputs.
    ///
    /// # Arguments
    ///
    /// * `f`         - The checksum, given the packet's bytes and the
    ///                 range of bits it covers, or `None` if it can't
    ///                 compute it.
    /// * `start`     - The first bit it covers.
    /// * `end`       - The bit after the last; one before `start` is
    ///                 `start`.
    /// * `field`     - The checksum field's name, for errors.
    /// * `algorithm` - The custom algorithm's name, for errors.
    ///
    /// # Returns
    ///
    /// What `f` gives.
    ///
    /// # Errors
    ///
    /// `ChecksumFailed`, naming the field and the algorithm, when `f`
    /// gives `None`.
    pub fn checksum_by<F>(
        &self,
        f: F,
        start: usize,
        end: usize,
        field: &'static str,
        algorithm: &'static str,
    ) -> Result<u64>
    where
        F: FnOnce(&[u8], usize, usize) -> Option<u64>,
    {
        crate::flat::custom_checksum(f, self.data, start, end)
            .ok_or(PacketError::ChecksumFailed { field, algorithm })
    }

    /// Skips padding, which must be in the packet.
    ///
    /// # Arguments
    ///
    /// * `bits`  - The padding's size in bits.
    /// * `field` - The padding's name, for errors.
    ///
    /// # Errors
    ///
    /// `Truncated` if the packet ends first, and `Unused` if the padding
    /// isn't zero when [`BitReader::set_check_unused`] asks.
    pub fn pad(&mut self, bits: usize, field: &'static str) -> Result<()> {
        self.need(bits, field)?;
        self.unused(self.pos, self.pos + bits, field)?;
        self.pos += bits;
        self.end = self.end.max(self.pos);
        Ok(())
    }

    /// Skips padding up to a position, as a container whose size varies
    /// ends.
    ///
    /// # Arguments
    ///
    /// * `end`   - The position, in bits from the packet's start.
    /// * `field` - The container's name, for errors.
    ///
    /// # Errors
    ///
    /// `BinarySpan` if binary data read under [`SPAN_REJECT`] that isn't
    /// whole bytes came before, which the container's size measures;
    /// `BadSize` if the reader is already past `end`; and as
    /// [`BitReader::pad`] says.
    pub fn pad_to(&mut self, end: usize, field: &'static str) -> Result<()> {
        // The container's size covers binary data whose span the readings
        // of incomplete 6 measure differently.
        if self.open_span != NO_SPAN {
            return Err(PacketError::BinarySpan { field });
        }
        if self.pos > end {
            return Err(PacketError::BadSize { field });
        }
        self.pad(end - self.pos, field)
    }

    /// Lays out binary data whose size another value gives in bits, just
    /// read, as `--resolve-open binary-span` says (incomplete 6), where
    /// that size isn't whole bytes: under [`SPAN_EXACT`] the next entry
    /// follows at once; under [`SPAN_WHOLE`] the rest of its last byte is
    /// skipped as bits no entry occupies; under [`SPAN_REJECT`] reading
    /// anything after it, a container's size that covers it, or a place
    /// from the packet's end refuses the packet; under
    /// [`SPAN_REJECT_NOW`] the packet is refused at once.
    ///
    /// # Arguments
    ///
    /// * `bits`  - The data's size in bits.
    /// * `mode`  - How it is laid out: [`SPAN_EXACT`], [`SPAN_WHOLE`],
    ///             [`SPAN_REJECT`] or [`SPAN_REJECT_NOW`].
    /// * `field` - The field's name, for errors.
    ///
    /// # Errors
    ///
    /// `BadSize` if the data is least significant bit first and more than
    /// a byte but not whole bytes, which XTCE gives no layout for
    /// (undefined 3, `partial-bit-order-binary`); `BinarySpan` as above;
    /// as [`BitReader::pad`]'s.
    pub fn binary_span(
        &mut self,
        bits: usize,
        mode: u8,
        field: &'static str,
    ) -> Result<()> {
        let part = bits % 8;
        if part == 0 {
            return Ok(());
        }
        if self.lsb && bits > 8 {
            return Err(PacketError::BadSize { field });
        }
        match mode {
            SPAN_WHOLE => self.pad(8 - part, field),
            SPAN_REJECT if !self.from_end => {
                self.open_span = self.open_span.min(self.pos);
                Ok(())
            }
            SPAN_REJECT | SPAN_REJECT_NOW => {
                Err(PacketError::BinarySpan { field })
            }
            _ => Ok(()),
        }
    }

    /// Gives the next whole bytes without reading them.  They must start
    /// on a byte boundary.
    ///
    /// # Arguments
    ///
    /// * `n`     - How many bytes, or `None` for the rest of the packet.
    /// * `field` - The field's name, for errors.
    ///
    /// # Returns
    ///
    /// The bytes.
    ///
    /// # Errors
    ///
    /// `BadPosition` if the position is not on a byte boundary, and
    /// `Truncated` if the packet has fewer than `n` bytes left.
    pub fn offer(
        &mut self,
        n: Option<usize>,
        field: &'static str,
    ) -> Result<&'a [u8]> {
        if !self.pos.is_multiple_of(8) {
            return Err(PacketError::BadPosition { field });
        }
        let start = self.pos / 8;
        let n = n.unwrap_or(self.data.len().saturating_sub(start));
        if start + n > self.data.len() {
            self.want((start + n) * 8);
            return Err(PacketError::Truncated { field });
        }
        let data: &'a [u8] = self.data;
        Ok(&data[start..start + n])
    }

    /// Moves past the bytes a transform took of those `offer` gave.
    ///
    /// # Arguments
    ///
    /// * `k`       - How many bytes the transform took.
    /// * `offered` - How many bytes `offer` gave it.
    /// * `raw`     - The bytes it must take, if the size is known.
    /// * `field`   - The field's name, for errors.
    ///
    /// # Errors
    ///
    /// `BadSize` if `k` is more than `offered` or differs from `raw`.
    pub fn took(
        &mut self,
        k: usize,
        offered: usize,
        raw: Option<usize>,
        field: &'static str,
    ) -> Result<()> {
        if k > offered || raw.is_some_and(|r| r != k) {
            return Err(PacketError::BadSize { field });
        }
        self.pos += 8 * k;
        self.end = self.end.max(self.pos);
        Ok(())
    }

    /// Reads data that a transform decodes: offers it the next `raw`
    /// bytes, or the rest of the packet when None, and moves past those it
    /// says it takes, which must be all `raw` of them.
    ///
    /// # Arguments
    ///
    /// * `f`     - The transform, or `None` if the document gives only the
    ///             other direction.
    /// * `raw`   - The encoded size in bytes, or `None` for the rest of the
    ///             packet.
    /// * `out`   - Where the transform puts the decoded bytes.
    /// * `field` - The field's name, for errors.
    ///
    /// # Returns
    ///
    /// How many bytes the transform wrote to `out`.
    ///
    /// # Errors
    ///
    /// `OneWay` if `f` is `None`, `InvalidValue` if the transform
    /// fails, `TooLong` if it makes more than `out` holds, and the errors
    /// of offering and taking the bytes (`BadPosition`, `Truncated`,
    /// `BadSize`).
    pub fn binary_from(
        &mut self,
        f: Option<BinaryFromFn>,
        raw: Option<usize>,
        out: &mut [u8],
        field: &'static str,
    ) -> Result<usize> {
        self.binary_from_by(f, raw, out, field)
    }

    /// Reads data that a transform decodes, as [`BitReader::binary_from`]
    /// does, with any function or closure of the same form as the
    /// transform, such as one that gives an algorithm its inputs.
    ///
    /// # Arguments
    ///
    /// * `f`     - The transform, or `None` if the document gives only the
    ///             other direction: given the bytes offered and `out`, it
    ///             gives how many it took and how many it made, or `None`
    ///             if they are invalid.
    /// * `raw`   - The encoded size in bytes, or `None` for the rest of the
    ///             packet.
    /// * `out`   - Where the transform puts the decoded bytes.
    /// * `field` - The field's name, for errors.
    ///
    /// # Returns
    ///
    /// How many bytes the transform wrote to `out`.
    ///
    /// # Errors
    ///
    /// As [`BitReader::binary_from`].
    pub fn binary_from_by<F>(
        &mut self,
        f: Option<F>,
        raw: Option<usize>,
        out: &mut [u8],
        field: &'static str,
    ) -> Result<usize>
    where
        F: FnOnce(&[u8], &mut [u8]) -> Option<(usize, usize)>,
    {
        let cap = out.len();
        self.binary_from_with(
            f.map(|f| move |d: &[u8]| f(d, out)),
            raw,
            cap,
            field,
        )
    }

    /// Reads data that a transform decodes, as [`BitReader::binary_from`]
    /// does, with a transform that keeps what it makes itself: a closure,
    /// such as one that calls Python.
    ///
    /// # Arguments
    ///
    /// * `f`     - The transform, or `None` if the document gives only the
    ///             other direction: given the bytes offered, it gives how
    ///             many it took and how many it made, or `None` if they
    ///             are invalid.
    /// * `raw`   - The encoded size in bytes, or `None` for the rest of the
    ///             packet.
    /// * `cap`   - The most bytes it may make.
    /// * `field` - The field's name, for errors.
    ///
    /// # Returns
    ///
    /// How many bytes the transform made.
    ///
    /// # Errors
    ///
    /// As [`BitReader::binary_from`].
    pub fn binary_from_with<F>(
        &mut self,
        f: Option<F>,
        raw: Option<usize>,
        cap: usize,
        field: &'static str,
    ) -> Result<usize>
    where
        F: FnOnce(&'a [u8]) -> Option<(usize, usize)>,
    {
        // None when the document gives only the other way.
        let f = f.ok_or(PacketError::OneWay { field })?;
        let data = self.offer(raw, field)?;
        let (k, n) = f(data).ok_or(PacketError::InvalidValue { field })?;
        if n > cap {
            return Err(PacketError::TooLong { field });
        }
        self.took(k, data.len(), raw, field)?;
        Ok(n)
    }

    /// Reads a time that a transform decodes, as `binary_from` reads
    /// bytes.
    ///
    /// # Arguments
    ///
    /// * `f`     - The transform, or `None` if the document gives only the
    ///             other direction.
    /// * `raw`   - The encoded size in bytes, or `None` for the rest of the
    ///             packet.
    /// * `field` - The field's name, for errors.
    ///
    /// # Returns
    ///
    /// The time in seconds.
    ///
    /// # Errors
    ///
    /// `OneWay` if `f` is `None`, `InvalidValue` if the transform
    /// fails, and the errors of offering and taking the bytes
    /// (`BadPosition`, `Truncated`, `BadSize`).
    pub fn time_from(
        &mut self,
        f: Option<TimeFromFn>,
        raw: Option<usize>,
        field: &'static str,
    ) -> Result<f64> {
        self.time_from_with(f, raw, field)
    }

    /// Reads a time that a transform decodes, as [`BitReader::time_from`]
    /// does, with any function or closure as the transform.
    ///
    /// # Arguments
    ///
    /// * `f`     - The transform, or `None` if the document gives only the
    ///             other direction: given the bytes offered, it gives how
    ///             many it took and the time, or `None` if they are
    ///             invalid.
    /// * `raw`   - The encoded size in bytes, or `None` for the rest of the
    ///             packet.
    /// * `field` - The field's name, for errors.
    ///
    /// # Returns
    ///
    /// The time in seconds.
    ///
    /// # Errors
    ///
    /// As [`BitReader::time_from`].
    pub fn time_from_with<F>(
        &mut self,
        f: Option<F>,
        raw: Option<usize>,
        field: &'static str,
    ) -> Result<f64>
    where
        F: FnOnce(&'a [u8]) -> Option<(usize, f64)>,
    {
        let f = f.ok_or(PacketError::OneWay { field })?;
        let data = self.offer(raw, field)?;
        let (k, s) = f(data).ok_or(PacketError::InvalidValue { field })?;
        self.took(k, data.len(), raw, field)?;
        Ok(s)
    }

    /// Reads a binary value of `bits` bits into a slice of
    /// `bits.div_ceil(8)` bytes, as [`BitReader::binary`] reads one.
    ///
    /// # Arguments
    ///
    /// * `bits`  - The value's size in bits.
    /// * `out`   - Filled in with the value; it must be
    ///             `bits.div_ceil(8)` bytes.
    /// * `field` - The field's name, for errors.
    ///
    /// # Errors
    ///
    /// `Truncated` if the packet ends first, and `TooLong` if `out` is
    /// the wrong size.
    pub fn binary_to(
        &mut self,
        bits: usize,
        out: &mut [u8],
        field: &'static str,
    ) -> Result<()> {
        if out.len() != bits.div_ceil(8) {
            return Err(PacketError::TooLong { field });
        }
        let mut sink = SliceSink { buf: out, len: 0 };
        self.binary_into(bits, &mut sink, field)
    }

    #[cfg(feature = "alloc")]
    /// Reads a binary value of any number of bits, which need not be byte
    /// aligned, in the string and binary bit order (see
    /// [`BitReader::set_lsb`]). A value that isn't whole bytes is held
    /// right-aligned, as a number is: its first byte has zeros above the
    /// bits that don't make a whole byte (tcs-xtce's reading of
    /// undefined 5).
    ///
    /// # Arguments
    ///
    /// * `bits`  - The value's size in bits.
    /// * `field` - The field's name, for errors.
    ///
    /// # Returns
    ///
    /// The value, in `bits.div_ceil(8)` bytes.
    ///
    /// # Errors
    ///
    /// `Truncated` if the packet ends first.
    pub fn binary(
        &mut self,
        bits: usize,
        field: &'static str,
    ) -> Result<Vec<u8>> {
        let mut out = Vec::new();
        self.binary_into(bits, &mut out, field)?;
        Ok(out)
    }

    #[cfg(feature = "alloc")]
    /// Reads a binary value as [`BitReader::binary`] does, into storage
    /// the caller keeps: nothing is allocated when it has room.
    ///
    /// # Arguments
    ///
    /// * `bits`  - The value's size in bits.
    /// * `out`   - Where it goes; what it held is replaced.
    /// * `field` - The field's name, for errors.
    ///
    /// # Errors
    ///
    /// `Truncated` if the packet ends first.
    pub fn binary_reuse(
        &mut self,
        bits: usize,
        out: &mut Vec<u8>,
        field: &'static str,
    ) -> Result<()> {
        out.clear();
        self.binary_into(bits, out, field)
    }

    /// Reads a binary value as [`BitReader::binary`] does, into a
    /// fixed-capacity vector.
    ///
    /// # Arguments
    ///
    /// * `bits`  - The value's size in bits.
    /// * `field` - The field's name, for errors.
    ///
    /// # Returns
    ///
    /// The value.
    ///
    /// # Errors
    ///
    /// `Truncated` if the packet ends first, and `TooLong` if the value
    /// does not fit in `N` bytes.
    pub fn fixed_binary<const N: usize>(
        &mut self,
        bits: usize,
        field: &'static str,
    ) -> Result<FixedBytes<N>> {
        let mut out = FixedBytes::new();
        self.binary_into(bits, &mut out, field)?;
        Ok(out)
    }

    /// Reads a binary value as [`BitReader::binary`] does, appending it
    /// to a sink.
    ///
    /// # Arguments
    ///
    /// * `bits`  - The value's size in bits.
    /// * `out`   - Where to append it.
    /// * `field` - The field's name, for errors.
    ///
    /// # Errors
    ///
    /// `Truncated` if the packet ends first, and `TooLong` if `out` cannot
    /// hold it.
    fn binary_into<S: ByteSink>(
        &mut self,
        bits: usize,
        out: &mut S,
        field: &'static str,
    ) -> Result<()> {
        let lead = bits % 8;
        if lead != 0 {
            self.need(bits, field)?;
            // Fewer than 8 bits, in the bit order of a byte's.
            let b = self.tag(lead as u32, field)? as u8;
            out.append(&[b], field)?;
        }
        self.bytes_into(bits / 8, out, field)
    }

    /// Counts the bytes from the current position to the end of the
    /// packet, for binary data that takes the rest of it (the Yamcs
    /// reading of a SizeInBits of -1, `--resolve-open
    /// negative-size:rest-of-packet`).
    ///
    /// # Arguments
    ///
    /// * `max`   - The most bytes the field holds.
    /// * `field` - The field's name, for errors.
    ///
    /// # Returns
    ///
    /// The field's size in bytes.
    ///
    /// # Errors
    ///
    /// `BadSize` unless the bits left are whole bytes, at most `max` of
    /// them.
    pub fn rest_bytes(&self, max: usize, field: &'static str) -> Result<usize> {
        let bits = (self.data.len() * 8).saturating_sub(self.pos);
        if !bits.is_multiple_of(8) || bits / 8 > max {
            return Err(PacketError::BadSize { field });
        }
        Ok(bits / 8)
    }

    /// Reads whole bytes, which need not be byte aligned, into a slice,
    /// in the string and binary bit order (see [`BitReader::set_lsb`]).
    ///
    /// # Arguments
    ///
    /// * `out`   - Filled in with as many bytes as it holds.
    /// * `field` - The field's name, for errors.
    ///
    /// # Errors
    ///
    /// `Truncated` if the packet ends first.
    pub fn bytes_to(
        &mut self,
        out: &mut [u8],
        field: &'static str,
    ) -> Result<()> {
        let n = out.len();
        let mut sink = SliceSink { buf: out, len: 0 };
        self.bytes_into(n, &mut sink, field)
    }

    #[cfg(feature = "alloc")]
    /// Reads whole bytes, which need not be byte aligned.
    ///
    /// # Arguments
    ///
    /// * `n`     - How many bytes.
    /// * `field` - The field's name, for errors.
    ///
    /// # Returns
    ///
    /// The bytes, in a new vector.
    ///
    /// # Errors
    ///
    /// `Truncated` if the packet ends first.
    pub fn bytes(&mut self, n: usize, field: &'static str) -> Result<Vec<u8>> {
        let mut out = Vec::new();
        self.bytes_into(n, &mut out, field)?;
        Ok(out)
    }

    /// Reads whole bytes, which need not be byte aligned, into a
    /// fixed-capacity vector.
    ///
    /// # Arguments
    ///
    /// * `n`     - How many bytes.
    /// * `field` - The field's name, for errors.
    ///
    /// # Returns
    ///
    /// The bytes.
    ///
    /// # Errors
    ///
    /// `Truncated` if the packet ends first, and `TooLong` if the bytes do
    /// not fit in `N`.
    pub fn fixed_bytes<const N: usize>(
        &mut self,
        n: usize,
        field: &'static str,
    ) -> Result<FixedBytes<N>> {
        let mut out = FixedBytes::new();
        self.bytes_into(n, &mut out, field)?;
        Ok(out)
    }

    /// Reads the bytes of strings and binary data, and their size tags,
    /// least significant bit first when `lsb`: each byte is a group of 8
    /// bits read as [`BitReader::ordered`] reads one, so its first bit
    /// is its least significant, wherever it starts.
    pub fn set_lsb(&mut self, lsb: bool) {
        self.lsb = lsb;
    }

    /// Reads one byte of a string or binary value, in its bit order.
    ///
    /// # Arguments
    ///
    /// * `field` - The field's name, for errors.
    ///
    /// # Returns
    ///
    /// The byte.
    ///
    /// # Errors
    ///
    /// `Truncated` if the packet ends first.
    fn byte(&mut self, field: &'static str) -> Result<u8> {
        Ok(if self.lsb {
            self.ordered(8, true, ByteOrder::Big, field)? as u8
        } else {
            self.be(8, field)? as u8
        })
    }

    /// Reads a string's size tag, in its bit order.  A tag of more than
    /// 64 bits starts with the bits above the 64 that hold its value,
    /// which must be zero: no string is that long.
    ///
    /// # Arguments
    ///
    /// * `bits`  - The tag's size in bits, at least 1.
    /// * `field` - The string's name, for errors.
    ///
    /// # Returns
    ///
    /// The tag's value.
    ///
    /// # Errors
    ///
    /// `Truncated` if the packet ends first, and `TooLong` if a tag of
    /// more than 64 bits has a value that 64 bits can't hold.
    pub fn tag(&mut self, bits: u32, field: &'static str) -> Result<u64> {
        self.tag_ordered(bits, false, field)
    }

    /// Reads a string's size tag, in its bit order, as [`BitReader::tag`]
    /// does, but with the 8-bit groups of a tag of more than a byte
    /// combined least significant first when `little`: least significant
    /// bit first, that makes the tag's bits one string, least significant
    /// first (`--resolve-open partial-bit-order:whole-value` for a tag that
    /// isn't whole bytes, `bit-order-scope:whole-value` for one that is,
    /// or `size-tag-byte-order:as-declared` with leastSignificantByteFirst);
    /// most significant bit first, it makes a tag of whole bytes little
    /// endian (`size-tag-byte-order:as-declared`). Otherwise they combine
    /// most significant first (`partial-bit-order:octet-groups`,
    /// `bit-order-scope:per-byte`).
    ///
    /// # Arguments
    ///
    /// * `bits`   - The tag's size in bits, at least 1.
    /// * `little` - Whether such a tag's groups combine least significant
    ///              first; most significant bit first, only for a tag of
    ///              whole bytes.
    /// * `field`  - The string's name, for errors.
    ///
    /// # Returns
    ///
    /// The tag's value.
    ///
    /// # Errors
    ///
    /// `Truncated` if the packet ends first, `TooLong` if 64 bits can't
    /// hold the tag's value, and `BadSize` for such a tag of more than
    /// 128 bits.
    pub fn tag_ordered(
        &mut self,
        bits: u32,
        little: bool,
        field: &'static str,
    ) -> Result<u64> {
        if bits > 8 && (little || (self.lsb && !bits.is_multiple_of(8))) {
            let order = if little {
                ByteOrder::Little
            } else {
                ByteOrder::Big
            };
            let v = self.wide(bits, self.lsb, order, field)?;
            return u64::try_from(v)
                .map_err(|_| PacketError::TooLong { field });
        }
        // The high bits come first in either bit order: a tag of more
        // than a byte under leastSignificantBitFirst is whole bytes here.
        let mut high = bits.saturating_sub(64);
        let mut over = 0u64;
        while high > 0 {
            let n = high.min(64);
            over |= self.be(n, field)?;
            high -= n;
        }
        let v = if self.lsb {
            self.ordered(bits.min(64), true, ByteOrder::Big, field)? as u64
        } else {
            self.be(bits.min(64), field)?
        };
        if over != 0 {
            return Err(PacketError::TooLong { field });
        }
        Ok(v)
    }

    #[cfg(feature = "alloc")]
    /// Reads whole bytes, which need not be byte aligned, into storage the
    /// caller keeps, as [`BitReader::bytes`] does: nothing is allocated
    /// when the storage has room for them.
    ///
    /// # Arguments
    ///
    /// * `n`     - How many bytes.
    /// * `out`   - Where they go; what it held is replaced.
    /// * `field` - The field's name, for errors.
    ///
    /// # Errors
    ///
    /// `Truncated` if the packet ends first.
    pub fn bytes_reuse(
        &mut self,
        n: usize,
        out: &mut Vec<u8>,
        field: &'static str,
    ) -> Result<()> {
        out.clear();
        self.bytes_into(n, out, field)
    }

    /// Reads whole bytes, which need not be byte aligned, and appends them
    /// to a sink.
    ///
    /// # Arguments
    ///
    /// * `n`     - How many bytes.
    /// * `out`   - Where to append them.
    /// * `field` - The field's name, for errors.
    ///
    /// # Errors
    ///
    /// `Truncated` if the packet ends first, and `TooLong` if `out` cannot
    /// hold them.
    fn bytes_into<S: ByteSink>(
        &mut self,
        n: usize,
        out: &mut S,
        field: &'static str,
    ) -> Result<()> {
        self.need(n.saturating_mul(8), field)?;
        if self.pos.is_multiple_of(8) && !self.lsb {
            let start = self.pos / 8;
            // Past the end only when `n` is 0, which reads nothing.
            let got = self.data.get(start..start + n).unwrap_or(&[]);
            out.append(got, field)?;
            self.pos += n * 8;
            self.end = self.end.max(self.pos);
            return Ok(());
        }
        for _ in 0..n {
            let b = self.byte(field)?;
            out.append(&[b], field)?;
        }
        Ok(())
    }
}

/// Where [`BitReader`] puts the bytes it reads: a `Vec`, or a
/// [`FixedBytes`] that never allocates.
trait ByteSink {
    /// Appends bytes to the sink.
    ///
    /// # Arguments
    ///
    /// * `bytes` - The bytes to append.
    /// * `field` - The field they belong to, for errors.
    ///
    /// # Errors
    ///
    /// `TooLong` if the sink cannot hold them.
    fn append(&mut self, bytes: &[u8], field: &'static str) -> Result<()>;

    /// Shortens the sink, dropping the bytes past a length.
    ///
    /// # Arguments
    ///
    /// * `len` - The length to keep, in bytes.
    fn truncate(&mut self, len: usize);

    /// Gives the bytes in the sink.
    ///
    /// # Returns
    ///
    /// The bytes.
    fn bytes(&self) -> &[u8];
}

#[cfg(feature = "alloc")]
impl ByteSink for Vec<u8> {
    fn append(&mut self, bytes: &[u8], _field: &'static str) -> Result<()> {
        self.extend_from_slice(bytes);
        Ok(())
    }
    fn truncate(&mut self, len: usize) {
        Vec::truncate(self, len);
    }
    fn bytes(&self) -> &[u8] {
        self
    }
}

/// The bytes [`BitReader::bytes_to`] fills: a slice, and how much of it
/// is filled.
struct SliceSink<'b> {
    /// The slice.
    buf: &'b mut [u8],
    /// How many of its bytes are filled, from the first.
    len: usize,
}

impl ByteSink for SliceSink<'_> {
    fn append(&mut self, bytes: &[u8], field: &'static str) -> Result<()> {
        let end = self.len + bytes.len();
        if end > self.buf.len() {
            return Err(PacketError::TooLong { field });
        }
        self.buf[self.len..end].copy_from_slice(bytes);
        self.len = end;
        Ok(())
    }
    fn truncate(&mut self, len: usize) {
        self.len = self.len.min(len);
    }
    fn bytes(&self) -> &[u8] {
        &self.buf[..self.len]
    }
}

impl<const N: usize> ByteSink for FixedBytes<N> {
    fn append(&mut self, bytes: &[u8], field: &'static str) -> Result<()> {
        self.extend_from_slice(bytes)
            .map_err(|_| PacketError::TooLong { field })
    }
    fn truncate(&mut self, len: usize) {
        FixedVec::truncate(self, len);
    }
    fn bytes(&self) -> &[u8] {
        self
    }
}

/// A reader of a value's `total`-bit encoding, which its segments gathered
/// into `raw` (the encoding's last bit least significant), held in `buf`.
pub fn segment_reader(
    buf: &mut [u8; 8],
    raw: u64,
    total: u32,
) -> BitReader<'_> {
    *buf = segment_bytes(raw, total);
    BitReader::new(buf)
}

/// Lays out a value's `total`-bit encoding, which its segments gathered
/// into `raw`, as [`segment_reader`] reads it.
///
/// # Arguments
///
/// * `raw`   - The encoding, its last bit least significant.
/// * `total` - Its size in bits, 1 to 64.
///
/// # Returns
///
/// The encoding's bits from the first byte's most significant bit on.
pub fn segment_bytes(raw: u64, total: u32) -> [u8; 8] {
    raw.checked_shl(64 - total).unwrap_or(0).to_be_bytes()
}

/// Gets the encoding at the start of 8 bytes, as [`segment_bytes`] puts
/// it there.
///
/// # Arguments
///
/// * `b`     - The bytes.
/// * `total` - The encoding's size in bits, 1 to 64.
///
/// # Returns
///
/// The encoding, its last bit least significant.
pub fn segment_bits(b: [u8; 8], total: u32) -> u64 {
    u64::from_be_bytes(b).checked_shr(64 - total).unwrap_or(0)
}

/// How the groups of 8 bits of a field combine (see
/// [`BitReader::ordered`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ByteOrder<'a> {
    /// The first group is the most significant (big endian).
    Big,
    /// The first group is the least significant (little endian).
    Little,
    /// The significance of each (whole) byte, as an XTCE byte order list
    /// gives it: 0 for the least significant. Generated code gives a
    /// constant; a program that reads a mission when it runs can borrow
    /// the list from it.
    List(&'a [u8]),
}

/// Reverses the bytes of a value of `bits` bits, padded to whole bytes,
/// as space_packet_parser does to read a little-endian value.
///
/// # Arguments
///
/// * `v`    - The value, in the low `8 * ceil(bits / 8)` bits.
/// * `bits` - Its size in bits, 1 to 64.
///
/// # Returns
///
/// The value with those bytes in the other order.
pub fn swap_bytes_padded(v: u64, bits: u32) -> u64 {
    // Up to 64 bits, the value fits in 64.
    swap_bytes_padded_wide(v.into(), bits) as u64
}

/// Reverses the bytes of a value of up to 128 bits, padded to whole bytes,
/// as space_packet_parser does to read a little-endian value, as
/// [`swap_bytes_padded`] does one of up to 64.
///
/// # Arguments
///
/// * `v`    - The value, in the low `8 * ceil(bits / 8)` bits.
/// * `bits` - Its size in bits, 1 to 128.
///
/// # Returns
///
/// The value with those bytes in the other order.
pub fn swap_bytes_padded_wide(v: u128, bits: u32) -> u128 {
    let n = bits.div_ceil(8) as usize;
    let b = v.to_le_bytes();
    let mut out = 0u128;
    for &x in &b[..n] {
        out = (out << 8) | u128::from(x);
    }
    out
}

/// Combines groups of bits into one value.
///
/// # Arguments
///
/// * `groups` - The groups as (value, length in bits), in stream order.
/// * `order`  - How the groups combine.
///
/// # Returns
///
/// The combined value.
fn combine(groups: &[(u8, u32)], order: ByteOrder) -> u128 {
    let mut v = 0u128;
    match order {
        ByteOrder::Big => {
            for &(g, n) in groups {
                v = (v << n) | g as u128;
            }
        }
        ByteOrder::Little => {
            let mut shift = 0;
            for &(g, n) in groups {
                v |= (g as u128) << shift;
                shift += n;
            }
        }
        ByteOrder::List(sig) => {
            for (&(g, _), &s) in groups.iter().zip(sig) {
                v |= (g as u128) << (8 * s as u32);
            }
        }
    }
    v
}

/// Finds the significance of the lowest bit of one 8-bit group of a
/// field.
///
/// # Arguments
///
/// * `bits`  - The field's size in bits.
/// * `done`  - The bits in the groups before this one.
/// * `n`     - The bits in this group, 1 to 8.
/// * `j`     - The group's index, in stream order.
/// * `order` - How the groups combine.
///
/// # Returns
///
/// The bit number, 0 for least significant, of the group's lowest bit.
pub fn group_shift(
    bits: u32,
    done: u32,
    n: u32,
    j: usize,
    order: ByteOrder,
) -> u32 {
    match order {
        ByteOrder::Big => bits - done - n,
        ByteOrder::Little => done,
        ByteOrder::List(sig) => 8 * sig[j] as u32,
    }
}

// --- error detection ---------------------------------------------------------

/// An XTCE ErrorDetectCorrect algorithm; the manual describes each.
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub enum Checksum {
    /// A CRC of `width` (1 to 64) bits.
    Crc {
        /// The bits of the shift register.
        width: u32,
        /// The polynomial, without its top bit.
        poly: u64,
        /// The shift register's value before the first bit.
        init: u64,
        /// What the remainder is XORed with last.
        final_xor: u64,
        /// Whether each byte of data is taken least significant bit
        /// first; with `little_endian`, each byte after the bytes are put
        /// in order (`--resolve-open data-reflect-direction:independent`).
        reflect_data: bool,
        /// Whether the remainder's bits are reversed before the final
        /// XOR.
        reflect_remainder: bool,
        /// Whether the remainder's bytes are reversed before the final
        /// XOR, after `reflect_remainder`'s reflection if both are set
        /// (`--resolve-open remainder-reflect:byte-swap`); the width must
        /// then be whole bytes.
        swap_remainder: bool,
        /// Whether the data is taken as little-endian words, and how
        /// (`--resolve-open data-reflect:little-endian`, incomplete 23);
        /// `None` takes its bytes in the order they come.
        little_endian: Option<LittleEndian>,
    },
    /// The sum of the bytes, modulo 2 to the given number of bits.
    Sum(u32),
    /// The BSD `sum` checksum, the 16-bit value of GNU `sum -r`: it
    /// rotates the sum right one bit before adding each octet
    /// (`--resolve-open checksum-unix-sum:bsd`, ambiguous 115). The bits
    /// it covers must be whole octets.
    UnixSum,
    /// Fletcher's checksum of the given number of bits: the two sums of
    /// words of half its bits, each taken most significant bit first,
    /// modulo 2 to that half less 1, the second sum above the first, as
    /// the published Fletcher-16 and Fletcher-32 values give them
    /// (`--resolve-open checksum-fletcher:b-first`, incomplete 25, for 16
    /// and 32 bits). The bits it covers must be whole octets; a last odd
    /// octet of a 16-bit word is padded with a zero octet.
    Fletcher(u32),
    /// Adler-32, as RFC 1950 defines it. The bits it covers must be whole
    /// octets.
    Adler32,
    /// Check digits of decimal digits, one in every 4 bits.
    Luhn,
    Verhoeff,
    Damm,
    /// The exclusive or of words of the given number of bits.
    Xor(u32),
    /// The parity bit; true for odd parity.
    Parity(bool),
    /// The application's function, given the packet's bytes and the range
    /// of bits it covers, and the name of its algorithm, which a
    /// `ChecksumFailed` gives: the function gives the checksum, or `None`
    /// if it can't compute it.
    Custom(fn(&[u8], usize, usize) -> Option<u64>, &'static str),
    /// RFC 1071's Internet checksum, for `sum16` under `--resolve-open
    /// checksum-sum:ones-complement` (incomplete 24): the ones'
    /// complement of the ones' complement sum (each carry out of the top
    /// bit added back in at the bottom) of words of the given number of
    /// bits, each taken most significant octet first, a last odd octet
    /// padded with a zero octet. The bits it covers must be whole octets.
    SumOnes(u32),
    /// The System V `sum` checksum, the value of GNU `sum -s`: the sum of
    /// the octets, folded twice to 16 bits by adding its upper half to its
    /// lower (`--resolve-open checksum-unix-sum:sysv`, ambiguous 115). The
    /// bits it covers must be whole octets.
    UnixSumSysv,
    /// Fletcher's checksum of the given number of bits (16 or 32) as RFC
    /// 1146 defines it, under `--resolve-open checksum-fletcher:a-first`
    /// (incomplete 25): two ones' complement accumulators of half its
    /// bits, A, the sum of the words, and B, the sum of A after each
    /// word, A in the upper half and B in the lower. For 32 bits the
    /// words are 16 bits, most significant octet first, a last odd octet
    /// padded with a zero octet. The bits it covers must be whole octets.
    FletcherAFirst(u32),
    /// [`Checksum::Fletcher`] with each 16-bit word taken least
    /// significant octet first, as the `fletcher` crate's Fletcher-32
    /// values are of little-endian words (`--resolve-open
    /// checksum-fletcher:b-first-little-endian`); for 16 bits, whose
    /// words are octets, the same as it.
    FletcherLe(u32),
}

/// How a CRC takes its data as little-endian words, its bytes put in
/// order last byte first (`--resolve-open data-reflect:little-endian`,
/// incomplete 23).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LittleEndian {
    /// What the data is cut into, whose bytes are put in order.
    pub word: DataWord,
    /// What is done with bits at the end that don't fill a word.
    pub tail: DataTail,
}

/// The words a CRC's little-endian data is cut into, from its start
/// (`--resolve-open data-reflect-word`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum DataWord {
    /// Words of the CRC's width, which must be whole bytes
    /// (`crc-width`).
    CrcWidth,
    /// One word, every bit the CRC covers, rounded up to whole bytes
    /// (`whole-data`).
    WholeData,
}

impl DataWord {
    /// Every word, in the order of their readings.
    pub const ALL: [DataWord; 2] = [DataWord::CrcWidth, DataWord::WholeData];

    /// Gives the word's reading, as `--resolve-open data-reflect-word`
    /// names it.
    ///
    /// # Returns
    ///
    /// The name.
    pub fn name(self) -> &'static str {
        match self {
            DataWord::CrcWidth => "crc-width",
            DataWord::WholeData => "whole-data",
        }
    }

    /// Finds the word a reading names.
    ///
    /// # Arguments
    ///
    /// * `name` - The reading, as [`DataWord::name`] gives it.
    ///
    /// # Returns
    ///
    /// The word, or `None` if no word has the name.
    pub fn from_name(name: &str) -> Option<DataWord> {
        DataWord::ALL.into_iter().find(|w| w.name() == name)
    }
}

/// What a CRC does with the bits at the end of its little-endian data
/// that don't fill a word (`--resolve-open data-reflect-tail`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum DataTail {
    /// They are refused: the CRC fails with [`PacketError::PartWord`]
    /// (`reject`).
    Reject,
    /// Zero bits are put before them to fill a word, whose bytes are
    /// then put in order, as a binary value is right-aligned
    /// (`pad-front`).
    PadFront,
    /// Zero bits are put after them to fill a word, whose bytes are then
    /// put in order (`pad-back`).
    PadBack,
    /// They are taken in the order they come, after the words (`leave`).
    Leave,
}

impl DataTail {
    /// Every way, in the order of their readings.
    pub const ALL: [DataTail; 4] = [
        DataTail::Reject,
        DataTail::PadFront,
        DataTail::PadBack,
        DataTail::Leave,
    ];

    /// Gives the way's reading, as `--resolve-open data-reflect-tail`
    /// names it.
    ///
    /// # Returns
    ///
    /// The name.
    pub fn name(self) -> &'static str {
        match self {
            DataTail::Reject => "reject",
            DataTail::PadFront => "pad-front",
            DataTail::PadBack => "pad-back",
            DataTail::Leave => "leave",
        }
    }

    /// Finds the way a reading names.
    ///
    /// # Arguments
    ///
    /// * `name` - The reading, as [`DataTail::name`] gives it.
    ///
    /// # Returns
    ///
    /// The way, or `None` if no way has the name.
    pub fn from_name(name: &str) -> Option<DataTail> {
        DataTail::ALL.into_iter().find(|t| t.name() == name)
    }
}

const VERHOEFF_D: [[u8; 10]; 10] = [
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
    [1, 2, 3, 4, 0, 6, 7, 8, 9, 5],
    [2, 3, 4, 0, 1, 7, 8, 9, 5, 6],
    [3, 4, 0, 1, 2, 8, 9, 5, 6, 7],
    [4, 0, 1, 2, 3, 9, 5, 6, 7, 8],
    [5, 9, 8, 7, 6, 0, 4, 3, 2, 1],
    [6, 5, 9, 8, 7, 1, 0, 4, 3, 2],
    [7, 6, 5, 9, 8, 2, 1, 0, 4, 3],
    [8, 7, 6, 5, 9, 3, 2, 1, 0, 4],
    [9, 8, 7, 6, 5, 4, 3, 2, 1, 0],
];
const VERHOEFF_P: [[u8; 10]; 8] = [
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
    [1, 5, 7, 6, 2, 8, 3, 0, 9, 4],
    [5, 8, 0, 3, 7, 9, 6, 1, 4, 2],
    [8, 9, 1, 6, 0, 4, 3, 5, 2, 7],
    [9, 4, 5, 3, 1, 2, 6, 8, 7, 0],
    [4, 2, 8, 6, 5, 7, 3, 9, 0, 1],
    [2, 7, 9, 3, 8, 0, 6, 4, 1, 5],
    [7, 0, 4, 6, 9, 1, 3, 2, 5, 8],
];
const VERHOEFF_INV: [u8; 10] = [0, 4, 3, 2, 1, 5, 6, 7, 8, 9];
const DAMM: [[u8; 10]; 10] = [
    [0, 3, 1, 7, 5, 9, 8, 6, 4, 2],
    [7, 0, 9, 2, 1, 5, 4, 8, 6, 3],
    [4, 2, 0, 6, 8, 7, 1, 3, 5, 9],
    [1, 7, 5, 0, 9, 8, 3, 4, 2, 6],
    [6, 1, 2, 3, 0, 4, 5, 9, 7, 8],
    [3, 6, 7, 4, 2, 0, 9, 5, 8, 1],
    [5, 8, 6, 9, 7, 2, 0, 1, 3, 4],
    [8, 9, 4, 5, 3, 6, 2, 0, 1, 7],
    [9, 4, 3, 8, 6, 1, 7, 2, 0, 5],
    [2, 5, 8, 1, 4, 3, 6, 7, 9, 0],
];

/// The bit at position `q` of `data`, most significant bit first.
fn bit_at(data: &[u8], q: usize) -> u64 {
    ((data[q / 8] >> (7 - q % 8)) & 1) as u64
}

/// The bits a checksum covers: a range of a packet's bits, less those
/// of a hole in it, such as the checksum's own field. The bits are taken
/// in order, as though the hole weren't there.
#[derive(Debug, Clone, Copy)]
struct Covered<'a> {
    /// The bytes the bits are in, most significant bit first.
    data: &'a [u8],
    /// The first bit.
    start: usize,
    /// Where the hole starts, within the range.
    hole: usize,
    /// The bits of the hole, all within the range.
    skip: usize,
    /// How many bits are covered.
    len: usize,
}

impl<'a> Covered<'a> {
    /// Gives the bits from `start` to `end`, less those from `skip` for
    /// `skip_bits`; the part of the hole outside the range is ignored.
    ///
    /// # Arguments
    ///
    /// * `data`      - The bytes the bits are in.
    /// * `start`     - The first bit.
    /// * `end`       - The bit after the last; before `start` means none.
    /// * `skip`      - The first bit of the hole.
    /// * `skip_bits` - The bits of the hole; 0 for none.
    ///
    /// # Returns
    ///
    /// The bits covered.
    fn new(
        data: &'a [u8],
        start: usize,
        end: usize,
        skip: usize,
        skip_bits: usize,
    ) -> Self {
        let end = end.max(start);
        let hole = skip.clamp(start, end);
        let stop = skip.saturating_add(skip_bits).clamp(start, end);
        let skip = stop.saturating_sub(hole);
        Self {
            data,
            start,
            hole,
            skip,
            len: end - start - skip,
        }
    }

    /// The `i`th bit covered.
    ///
    /// # Arguments
    ///
    /// * `i` - Which bit, counted from 0; less than `len`.
    ///
    /// # Returns
    ///
    /// The bit, 0 or 1.
    fn bit(&self, i: usize) -> u64 {
        let q = self.start + i;
        bit_at(self.data, if q >= self.hole { q + self.skip } else { q })
    }
}

/// Calls a function with each word of the bits a checksum covers; a last
/// partial word is padded with zero bits.
///
/// # Arguments
///
/// * `bits`  - The bits.
/// * `width` - The word size in bits, 1 to 64.
/// * `f`     - Called with each word and how many of its bits are data.
fn for_words(bits: &Covered<'_>, width: u32, mut f: impl FnMut(u64, u32)) {
    let mut q = 0;
    while q < bits.len {
        let n = (bits.len - q).min(width as usize) as u32;
        let mut w = 0u64;
        for i in 0..n as usize {
            w = (w << 1) | bits.bit(q + i);
        }
        f(w << (width - n), n);
        q += n as usize;
    }
}

/// Gives a CRC the bits it covers as little-endian words
/// (`--resolve-open data-reflect:little-endian`, incomplete 23): the bits
/// are cut into words from their start, and each word's bytes are given
/// last byte first; bits at the end that don't fill a word are taken as
/// `le.tail` says.
///
/// # Arguments
///
/// * `cov`   - The bits covered.
/// * `width` - The CRC's width in bits.
/// * `le`    - The words, and what is done with the bits left over.
/// * `field` - The checksum field's name, for errors.
/// * `feed`  - Called with each byte, or with fewer bits at the end under
///             [`DataTail::Leave`], and how many bits it has, in the low
///             bits of a word.
///
/// # Errors
///
/// `InvalidValue` if the words are the CRC's width and that isn't whole
/// bytes, which have no byte order; `PartWord` if bits are left over
/// under [`DataTail::Reject`].
fn little_endian_bytes(
    cov: &Covered<'_>,
    width: u32,
    le: LittleEndian,
    field: &'static str,
    feed: &mut impl FnMut(u64, u32),
) -> Result<()> {
    let len = cov.len;
    // The unit the data must be a whole number of: a word, or a byte of
    // the one word that is the whole data.
    let unit = match le.word {
        DataWord::CrcWidth => width as usize,
        DataWord::WholeData => 8,
    };
    let word = match le.word {
        DataWord::CrcWidth if !width.is_multiple_of(8) => {
            return Err(PacketError::InvalidValue { field })
        }
        DataWord::CrcWidth => width as usize,
        DataWord::WholeData => len.next_multiple_of(8),
    };
    if len == 0 {
        return Ok(());
    }
    let whole = len / word;
    // Gives a word's bytes, last first, the word's bit i being bit(i).
    let mut put = |bit: &dyn Fn(usize) -> u64| {
        for b in (0..word / 8).rev() {
            let g = (0..8).fold(0u64, |g, i| (g << 1) | bit(8 * b + i));
            feed(g, 8);
        }
    };
    for k in 0..whole {
        put(&|i| cov.bit(k * word + i));
    }
    let base = whole * word;
    let rest = len - base;
    if rest == 0 {
        return Ok(());
    }
    match le.tail {
        DataTail::Reject => {
            return Err(PacketError::PartWord {
                field,
                bits: len,
                word: unit,
            })
        }
        DataTail::PadFront => {
            let pad = word - rest;
            put(&|i| if i < pad { 0 } else { cov.bit(base + i - pad) });
        }
        DataTail::PadBack => {
            put(&|i| if i < rest { cov.bit(base + i) } else { 0 });
        }
        DataTail::Leave => {
            let mut q = 0;
            while q < rest {
                let n = (rest - q).min(8);
                let g =
                    (0..n).fold(0u64, |g, i| (g << 1) | cov.bit(base + q + i));
                feed(g, n as u32);
                q += n;
            }
        }
    }
    Ok(())
}

/// Reverses the order of the low bits of a word.
///
/// # Arguments
///
/// * `v`    - The word.
/// * `bits` - How many low bits to reverse, 0 to 64.
///
/// # Returns
///
/// The reversed bits; those above `bits` are zero.
pub fn reflect(v: u64, bits: u32) -> u64 {
    if bits == 0 {
        0
    } else {
        v.reverse_bits() >> (64 - bits)
    }
}

/// Calls a function with each decimal digit, one in every 4 bits, of the
/// bits a checksum covers.
///
/// # Arguments
///
/// * `bits`  - The bits.
/// * `field` - The checksum field's name, for errors.
/// * `f`     - Called with each digit, even one above 9.
///
/// # Errors
///
/// `InvalidValue` if any digit is above 9.
fn digits(
    bits: &Covered<'_>,
    field: &'static str,
    mut f: impl FnMut(u64),
) -> Result<()> {
    let mut bad = false;
    for_words(bits, 4, |d, _| {
        bad |= d > 9;
        f(d);
    });
    if bad {
        Err(PacketError::InvalidValue { field })
    } else {
        Ok(())
    }
}

/// Refuses bits a checksum covers that aren't a whole number of octets,
/// for a checksum that takes its data in octets, or in 16-bit words of
/// whole octets: nothing that defines it says what is done with a last
/// partial octet (undefined 142).
///
/// # Arguments
///
/// * `cov`   - The bits.
/// * `field` - The checksum field's name, for errors.
///
/// # Errors
///
/// `BadSize` if they aren't whole octets.
fn whole_octets(cov: &Covered<'_>, field: &'static str) -> Result<()> {
    if cov.len.is_multiple_of(8) {
        Ok(())
    } else {
        Err(PacketError::BadSize { field })
    }
}

/// Adds two numbers of a given number of bits in ones' complement: a
/// carry out of the top bit is added back in at the bottom, as RFC 1071
/// and RFC 1146 add.
///
/// # Arguments
///
/// * `a`    - One number, below 2 to `bits`.
/// * `b`    - The other, below 2 to `bits`.
/// * `bits` - The bits, 1 to 32.
///
/// # Returns
///
/// The sum, below 2 to `bits`.
fn ones_add(a: u64, b: u64, bits: u32) -> u64 {
    let c = a + b;
    (c & mask(bits)) + (c >> bits)
}

/// Computes an XTCE ErrorDetectCorrect algorithm over a range of bits.
///
/// # Arguments
///
/// * `spec`  - The algorithm.
/// * `data`  - The bytes the bits are in.
/// * `start` - The first bit.
/// * `end`   - The bit after the last; before `start` means none.
/// * `field` - The checksum field's name, for errors.
///
/// # Returns
///
/// The checksum.
///
/// # Errors
///
/// `InvalidValue` if a Luhn, Verhoeff or Damm digit is above 9, or if a
/// CRC swaps the bytes of a remainder, or takes its data in words of its
/// width, that aren't whole bytes; `PartWord` if a CRC's little-endian
/// data isn't a whole number of words under [`DataTail::Reject`].
pub fn checksum(
    spec: &Checksum,
    data: &[u8],
    start: usize,
    end: usize,
    field: &'static str,
) -> Result<u64> {
    checksum_skip(spec, data, start, end, 0, 0, field)
}

/// Computes an XTCE ErrorDetectCorrect algorithm over a range of bits
/// less a hole in it, such as the check's own field (`--resolve-open
/// check-span:exclude-field`): the bits after the hole follow those
/// before it as though it weren't there.
///
/// # Arguments
///
/// * `spec`      - The algorithm, not [`Checksum::Custom`] unless the
///                 hole is empty.
/// * `data`      - The bytes the bits are in.
/// * `start`     - The first bit.
/// * `end`       - The bit after the last; before `start` means none.
/// * `skip`      - The first bit of the hole.
/// * `skip_bits` - The bits of the hole; the part outside the range is
///                 ignored, and 0 leaves none.
/// * `field`     - The checksum field's name, for errors.
///
/// # Returns
///
/// The checksum.
///
/// # Errors
///
/// `InvalidValue` if a Luhn, Verhoeff or Damm digit is above 9, or if a
/// CRC swaps the bytes of a remainder, or takes its data in words of its
/// width, that aren't whole bytes; `PartWord` if a CRC's little-endian
/// data isn't a whole number of words under [`DataTail::Reject`];
/// `NoAlgorithm` for a custom checksum with a hole, which it can't be
/// given; and `ChecksumFailed` when a custom checksum's function gives
/// `None`.
#[allow(clippy::too_many_arguments)] // what generated code passes
pub fn checksum_skip(
    spec: &Checksum,
    data: &[u8],
    start: usize,
    end: usize,
    skip: usize,
    skip_bits: usize,
    field: &'static str,
) -> Result<u64> {
    let cov = Covered::new(data, start, end, skip, skip_bits);
    let end = end.max(start);
    Ok(match *spec {
        Checksum::Crc {
            width,
            poly,
            init,
            final_xor,
            reflect_data,
            reflect_remainder,
            swap_remainder,
            little_endian,
        } => {
            if swap_remainder && width % 8 != 0 {
                return Err(PacketError::InvalidValue { field });
            }
            let (top, m) = (1u64 << (width - 1), mask(width));
            let mut reg = init;
            let mut feed = |g: u64, n: u32| {
                let g = if reflect_data { reflect(g, n) } else { g };
                for i in (0..n).rev() {
                    let carry = (reg & top != 0) != ((g >> i) & 1 == 1);
                    reg = (reg << 1) & m;
                    if carry {
                        reg ^= poly;
                    }
                }
            };
            match little_endian {
                None => for_words(&cov, 8, |g, n| feed(g >> (8 - n), n)),
                Some(le) => {
                    little_endian_bytes(&cov, width, le, field, &mut feed)?
                }
            }
            if reflect_remainder {
                reg = reflect(reg, width);
            }
            if swap_remainder {
                reg = reg.swap_bytes() >> (64 - width);
            }
            reg ^ final_xor
        }
        Checksum::Sum(bits) => {
            let mut c = 0u64;
            for_words(&cov, 8, |b, _| c = c.wrapping_add(b));
            c & mask(bits)
        }
        Checksum::UnixSum => {
            whole_octets(&cov, field)?;
            let mut c = 0u64;
            for_words(&cov, 8, |b, _| {
                c = ((c >> 1) + ((c & 1) << 15) + b) & 0xffff;
            });
            c
        }
        Checksum::Fletcher(bits) | Checksum::FletcherLe(bits) => {
            whole_octets(&cov, field)?;
            let half = bits / 2;
            let m = mask(half);
            let swap = matches!(*spec, Checksum::FletcherLe(32));
            let (mut a, mut b) = (0u64, 0u64);
            for_words(&cov, half, |w, _| {
                // A 16-bit word's octets the other way round.
                let w = if swap { w.swap_bytes() >> 48 } else { w };
                a = (a + w) % m;
                b = (b + a) % m;
            });
            (b << half) | a
        }
        Checksum::Adler32 => {
            whole_octets(&cov, field)?;
            let (mut a, mut b) = (1u64, 0u64);
            for_words(&cov, 8, |w, _| {
                a = (a + w) % 65521;
                b = (b + a) % 65521;
            });
            (b << 16) | a
        }
        Checksum::Luhn => {
            // The digits are counted from the right; there is one in every
            // 4 bits, the last padded.
            let n = cov.len.div_ceil(4);
            let (mut k, mut total) = (0usize, 0u64);
            digits(&cov, field, |d| {
                let mut d = d;
                if (n - 1 - k).is_multiple_of(2) {
                    d *= 2;
                    if d > 9 {
                        d -= 9;
                    }
                }
                total += d;
                k += 1;
            })?;
            (10 - total % 10) % 10
        }
        Checksum::Verhoeff => {
            // Verhoeff walks the digits from the right, reading each where
            // it lies; a last partial digit is padded.
            let n = cov.len.div_ceil(4);
            let mut c = 0usize;
            for i in 0..n {
                let q = 4 * (n - 1 - i);
                let mut d = 0usize;
                for b in 0..4 {
                    let bit = if q + b < cov.len { cov.bit(q + b) } else { 0 };
                    d = (d << 1) | bit as usize;
                }
                if d > 9 {
                    return Err(PacketError::InvalidValue { field });
                }
                c = VERHOEFF_D[c][VERHOEFF_P[(i + 1) % 8][d] as usize] as usize;
            }
            VERHOEFF_INV[c] as u64
        }
        Checksum::Damm => {
            let mut c = 0usize;
            digits(&cov, field, |d| {
                c = DAMM[c][(d as usize).min(9)] as usize;
            })?;
            c as u64
        }
        Checksum::SumOnes(bits) => {
            whole_octets(&cov, field)?;
            let m = mask(bits);
            let mut c = 0u64;
            for_words(&cov, bits, |w, _| c = ones_add(c, w, bits));
            !c & m
        }
        Checksum::UnixSumSysv => {
            whole_octets(&cov, field)?;
            let mut c = 0u32;
            for_words(&cov, 8, |b, _| c = c.wrapping_add(b as u32));
            let r = (c & 0xffff) + (c >> 16);
            ((r & 0xffff) + (r >> 16)) as u64
        }
        Checksum::FletcherAFirst(bits) => {
            whole_octets(&cov, field)?;
            let half = bits / 2;
            let (mut a, mut b) = (0u64, 0u64);
            for_words(&cov, half, |w, _| {
                a = ones_add(a, w, half);
                b = ones_add(b, a, half);
            });
            (a << half) | b
        }
        Checksum::Xor(bits) => {
            let mut c = 0u64;
            for_words(&cov, bits, |w, _| c ^= w);
            c
        }
        Checksum::Parity(odd) => {
            let mut ones = odd as u64;
            for_words(&cov, 8, |b, _| ones += b.count_ones() as u64);
            ones & 1
        }
        Checksum::Custom(..) if cov.skip != 0 => {
            return Err(PacketError::NoAlgorithm { name: field })
        }
        Checksum::Custom(f, algorithm) => f(data, start, end)
            .ok_or(PacketError::ChecksumFailed { field, algorithm })?,
    })
}

// --- integers ----------------------------------------------------------------

/// How a signed integer is laid out on the wire.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum IntEncoding {
    Unsigned,
    TwosComplement,
    SignMagnitude,
    OnesComplement,
}

impl IntEncoding {
    /// Looks up an integer encoding by its XTCE name.
    ///
    /// # Arguments
    ///
    /// * `name` - The name, such as `twosComplement`.
    ///
    /// # Returns
    ///
    /// The encoding, or `None` for a name that is not one.
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "unsigned" => Self::Unsigned,
            "twosComplement" => Self::TwosComplement,
            "signMagnitude" => Self::SignMagnitude,
            "onesComplement" => Self::OnesComplement,
            _ => return None,
        })
    }
}

/// Converts a raw field to its signed value.
///
/// # Arguments
///
/// * `raw`  - The raw field.
/// * `bits` - The field's size in bits, 1 to 64.
/// * `enc`  - Its integer encoding.
///
/// # Returns
///
/// The signed value.
pub fn to_signed(raw: u64, bits: u32, enc: IntEncoding) -> i64 {
    let sign = bits < 64 && (raw >> (bits - 1)) & 1 == 1
        || bits == 64 && (raw >> 63) == 1;
    let magnitude = raw & mask(bits - 1);
    match enc {
        IntEncoding::Unsigned => raw as i64,
        IntEncoding::TwosComplement => {
            if sign && bits < 64 {
                (raw | !mask(bits)) as i64
            } else {
                raw as i64
            }
        }
        IntEncoding::SignMagnitude => {
            if sign {
                -(magnitude as i64)
            } else {
                magnitude as i64
            }
        }
        IntEncoding::OnesComplement => {
            if sign {
                -((!raw & mask(bits - 1)) as i64)
            } else {
                magnitude as i64
            }
        }
    }
}

/// Converts a signed value to its raw field, checking that it fits.
///
/// # Arguments
///
/// * `v`     - The value.
/// * `bits`  - The field's size in bits, 1 to 64.
/// * `enc`   - Its integer encoding.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The raw field.
///
/// # Errors
///
/// `OutOfRange` if the field cannot hold the value.
pub fn from_signed(
    v: i64,
    bits: u32,
    enc: IntEncoding,
    field: &'static str,
) -> Result<u64> {
    let out = Err(PacketError::OutOfRange { field });
    let limit = mask(bits - 1);
    match enc {
        IntEncoding::Unsigned => {
            if v < 0 {
                out
            } else {
                from_unsigned(v as u64, bits, field)
            }
        }
        IntEncoding::TwosComplement => {
            let lo = -(limit as i128) - 1;
            if (v as i128) < lo || (v as i128) > limit as i128 {
                out
            } else {
                Ok(v as u64 & mask(bits))
            }
        }
        IntEncoding::SignMagnitude | IntEncoding::OnesComplement => {
            let m = v.unsigned_abs();
            if m > limit {
                out
            } else if v >= 0 {
                Ok(m)
            } else if enc == IntEncoding::SignMagnitude {
                Ok((1 << (bits - 1)) | m)
            } else {
                Ok(!m & mask(bits))
            }
        }
    }
}

/// Checks that an unsigned value fits in a field.
///
/// # Arguments
///
/// * `v`     - The value.
/// * `bits`  - The field's size in bits.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The value, unchanged.
///
/// # Errors
///
/// `OutOfRange` if it does not fit in `bits` bits.
pub fn from_unsigned(v: u64, bits: u32, field: &'static str) -> Result<u64> {
    if v > mask(bits) {
        Err(PacketError::OutOfRange { field })
    } else {
        Ok(v)
    }
}

/// Decodes a raw integer as unsigned or signed, as a float.
///
/// # Arguments
///
/// * `raw`  - The raw field.
/// * `bits` - The field's size in bits, 1 to 64.
/// * `enc`  - Its integer encoding.
///
/// # Returns
///
/// The field's value as a double.
pub fn int_to_f64(raw: u64, bits: u32, enc: IntEncoding) -> f64 {
    match enc {
        IntEncoding::Unsigned => raw as f64,
        _ => to_signed(raw, bits, enc) as f64,
    }
}

/// Says how a BCD field's bits hold its digits: packed BCD has a digit in
/// every 4 bits; (unpacked) BCD one in the low 4 bits of every byte, and,
/// in a field of whole bytes and 4 bits more (`--resolve-open
/// bcd-size:nibbles`), one in the 4 bits before the bytes, at its most
/// significant end.
///
/// # Arguments
///
/// * `bits`   - The field's size in bits.
/// * `packed` - Whether it is packed BCD.
///
/// # Returns
///
/// The bits each of its groups but a leading one has, 4 or 8, and
/// whether it has a leading 4-bit group.
fn bcd_layout(bits: u32, packed: bool) -> (u32, bool) {
    if packed {
        (4, false)
    } else {
        (8, bits % 8 == 4)
    }
}

/// Decodes a BCD field: packed BCD has a decimal digit in every 4 bits,
/// and (unpacked) BCD one in the low 4 bits of every byte, whose high 4
/// bits are zero, and in a field of whole bytes and 4 bits more one in
/// the 4 bits before the bytes; the first digit is the most significant.
///
/// # Arguments
///
/// * `raw`    - The raw field.
/// * `bits`   - The field's size in bits.
/// * `packed` - Whether it is packed BCD.
/// * `field`  - The field's name, for errors.
///
/// # Returns
///
/// The field's value.
///
/// # Errors
///
/// `InvalidValue` if a digit is above 9 or an unpacked byte's high bits
/// are not zero.
pub fn bcd_decode(
    raw: u64,
    bits: u32,
    packed: bool,
    field: &'static str,
) -> Result<u64> {
    let (width, lead) = bcd_layout(bits, packed);
    let mut v = 0u64;
    let mut shift = bits;
    if lead {
        shift -= 4;
        v = (raw >> shift) & mask(4);
        if v > 9 {
            return Err(PacketError::InvalidValue { field });
        }
    }
    while shift >= width {
        shift -= width;
        let d = (raw >> shift) & mask(width);
        if d > 9 {
            return Err(PacketError::InvalidValue { field });
        }
        v = v * 10 + d;
    }
    Ok(v)
}

/// Encodes a value as a BCD field, as [`bcd_decode`] decodes it.
///
/// # Arguments
///
/// * `v`      - The value.
/// * `bits`   - The field's size in bits.
/// * `packed` - Whether it is packed BCD.
/// * `field`  - The field's name, for errors.
///
/// # Returns
///
/// The raw field.
///
/// # Errors
///
/// `OutOfRange` unless the field's digits hold the value.
pub fn bcd_encode(
    v: u64,
    bits: u32,
    packed: bool,
    field: &'static str,
) -> Result<u64> {
    let (width, lead) = bcd_layout(bits, packed);
    let groups = bits / width;
    let (mut raw, mut rest) = (0u64, v);
    for i in 0..groups {
        raw |= (rest % 10) << (i * width);
        rest /= 10;
    }
    if lead {
        raw |= (rest % 10) << (bits - 4);
        rest /= 10;
    }
    // Whatever is left is more than the digits hold.
    if rest != 0 {
        return Err(PacketError::OutOfRange { field });
    }
    Ok(raw)
}

// --- integers of more than 64 bits -------------------------------------------
//
// Integers are at most 128 bits, tcs-xtce's limit, so that each fits two
// 64-bit words: a raw field of more than 64 bits is a u128, and its value a
// u128 or an i128.

/// The most bits an integer field may have: tcs-xtce's limit.
pub const MAX_INT_BITS: u32 = 128;

/// Keeps the low bits of a value.
///
/// # Arguments
///
/// * `v`    - The value.
/// * `bits` - How many of its bits to keep, 0 to 128.
///
/// # Returns
///
/// The value with every bit from `bits` up cleared.
fn low_bits(v: u128, bits: u32) -> u128 {
    if bits >= 128 {
        v
    } else {
        v & ((1u128 << bits) - 1)
    }
}

/// Converts a raw field of more than 64 bits to its signed value, as
/// [`to_signed`] does.
///
/// # Arguments
///
/// * `raw`  - The raw field.
/// * `bits` - The field's size in bits, 1 to 128.
/// * `enc`  - Its integer encoding.
///
/// # Returns
///
/// The signed value; for [`IntEncoding::Unsigned`], the raw field's bits.
pub fn wide_to_signed(raw: u128, bits: u32, enc: IntEncoding) -> i128 {
    let negative = bits >= 1 && (raw >> (bits - 1)) & 1 != 0;
    if enc == IntEncoding::Unsigned || !negative {
        return raw as i128;
    }
    match enc {
        IntEncoding::TwosComplement => {
            let k = 128 - bits;
            ((raw << k) as i128) >> k
        }
        IntEncoding::OnesComplement => -(low_bits(!raw, bits - 1) as i128),
        _ => -(low_bits(raw, bits - 1) as i128),
    }
}

/// Checks that an unsigned value of more than 64 bits fits in a field.
///
/// # Arguments
///
/// * `v`     - The value.
/// * `bits`  - The field's size in bits, 1 to 128.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The value, unchanged.
///
/// # Errors
///
/// `OutOfRange` if it does not fit in `bits` bits.
pub fn wide_from_unsigned(
    v: u128,
    bits: u32,
    field: &'static str,
) -> Result<u128> {
    if low_bits(v, bits) != v {
        return Err(PacketError::OutOfRange { field });
    }
    Ok(v)
}

/// Converts a signed value to its raw field of more than 64 bits,
/// checking that it fits, as [`from_signed`] does.
///
/// # Arguments
///
/// * `v`     - The value.
/// * `bits`  - The field's size in bits, 1 to 128.
/// * `enc`   - Its integer encoding.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The raw field.
///
/// # Errors
///
/// `OutOfRange` if the encoding can't hold the value in `bits` bits.
pub fn wide_from_signed(
    v: i128,
    bits: u32,
    enc: IntEncoding,
    field: &'static str,
) -> Result<u128> {
    let out = Err(PacketError::OutOfRange { field });
    match enc {
        IntEncoding::Unsigned if v < 0 => out,
        IntEncoding::Unsigned => wide_from_unsigned(v as u128, bits, field),
        IntEncoding::TwosComplement => {
            // It fits if the bits from its sign bit up are all the same.
            let k = 128 - bits;
            if (v << k) >> k != v {
                return out;
            }
            Ok(low_bits(v as u128, bits))
        }
        _ => {
            let magnitude = v.unsigned_abs();
            if low_bits(magnitude, bits - 1) != magnitude {
                return out;
            }
            if v >= 0 {
                Ok(magnitude)
            } else if enc == IntEncoding::SignMagnitude {
                Ok(magnitude | 1u128 << (bits - 1))
            } else {
                Ok(low_bits(!magnitude, bits))
            }
        }
    }
}

/// [`int_to_f64`] for fields of more than 64 bits: rounded to the nearest
/// double, ties to even.
///
/// # Arguments
///
/// * `raw`  - The raw field.
/// * `bits` - The bits of the field, 1 to 128.
/// * `enc`  - Its integer encoding.
///
/// # Returns
///
/// The field's value as a double.
pub fn wide_int_to_f64(raw: u128, bits: u32, enc: IntEncoding) -> f64 {
    if enc == IntEncoding::Unsigned {
        raw as f64
    } else {
        wide_to_signed(raw, bits, enc) as f64
    }
}

/// How a value is rounded to an integer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Rounding {
    /// Half away from zero, tcs-xtce's `calibrated-rounding:half-away`.
    HalfAway,
    /// Half up, towards +infinity, as Java's `Math.round` does. A value
    /// that rounds below 0 is out of range for an unsigned integer, as
    /// under every other rounding, whether decoded or encoded.
    HalfUp,
    /// Towards zero, as a Java cast does, and a C cast of a float to an
    /// integer; tcs-xtce's `calibrated-rounding:toward-zero`.
    Trunc,
    /// Half to even, IEEE 754's default rounding, tcs-xtce's
    /// `calibrated-rounding:half-even`.
    HalfEven,
}

/// Rounds a value to an integer.
///
/// # Arguments
///
/// * `x`    - The value.
/// * `mode` - How.
///
/// # Returns
///
/// The integer, as a double; an infinity or NaN stays one. A value
/// that rounds below 0 stays below 0, for the caller to refuse where
/// the integer is unsigned.
pub fn rounded(x: f64, mode: Rounding) -> f64 {
    match mode {
        Rounding::HalfAway => math::round(x),
        Rounding::Trunc => math::trunc(x),
        Rounding::HalfEven => math::roundeven(x),
        Rounding::HalfUp => {
            let i = math::floor(x);
            if x - i >= 0.5 {
                i + 1.0
            } else {
                i
            }
        }
    }
}

/// [`f64_to_int`] for fields of more than 64 bits: rounds an engineering
/// value to a raw field.
///
/// # Arguments
///
/// * `x`     - The engineering value, after any inverse calibrator.
/// * `bits`  - The bits of the field, 1 to 128.
/// * `enc`   - Its integer encoding.
/// * `field` - The field's name, for errors.
/// * `mode`  - How it is rounded.
///
/// # Returns
///
/// The raw field.
///
/// # Errors
///
/// `OutOfRange` unless the field holds the rounded value; for an
/// unsigned field, under every rounding, if it rounds below 0.
pub fn f64_to_wide(
    x: f64,
    bits: u32,
    enc: IntEncoding,
    field: &'static str,
    mode: Rounding,
) -> Result<u128> {
    let unsigned = enc == IntEncoding::Unsigned;
    let r = rounded(x, mode);
    // 2^128 and 2^127, which no u128 and i128 reach.
    let two_128 = f64::from_bits(u64::from(1023 + 128u32) << 52);
    let fail = Err(PacketError::OutOfRange { field });
    if !r.is_finite() {
        return fail;
    }
    if unsigned {
        if r < 0.0 || r >= two_128 {
            return fail;
        }
        return wide_from_unsigned(r as u128, bits, field);
    }
    if r < -two_128 / 2.0 || r >= two_128 / 2.0 {
        return fail;
    }
    wide_from_signed(r as i128, bits, enc, field)
}

/// Decodes a BCD field of more than 64 bits, as [`bcd_decode`] does.
///
/// # Arguments
///
/// * `raw`    - The raw field.
/// * `bits`   - The field's size in bits, at most 128.
/// * `packed` - Whether it is packed BCD.
/// * `field`  - The field's name, for errors.
///
/// # Returns
///
/// The field's value.
///
/// # Errors
///
/// `InvalidValue` if a digit is above 9 or an unpacked byte's high bits
/// are not zero.
pub fn wide_bcd_decode(
    raw: u128,
    bits: u32,
    packed: bool,
    field: &'static str,
) -> Result<u128> {
    let (width, lead) = bcd_layout(bits, packed);
    let (mut v, mut shift) = (0u128, bits);
    if lead {
        shift -= 4;
        v = low_bits(raw >> shift, 4);
        if v > 9 {
            return Err(PacketError::InvalidValue { field });
        }
    }
    while shift >= width {
        shift -= width;
        let d = low_bits(raw >> shift, width);
        if d > 9 {
            return Err(PacketError::InvalidValue { field });
        }
        // At most 32 digits, which a u128 holds.
        v = v * 10 + d;
    }
    Ok(v)
}

/// Encodes a value as a BCD field of more than 64 bits, as
/// [`bcd_encode`] does.
///
/// # Arguments
///
/// * `v`      - The value.
/// * `bits`   - The field's size in bits, at most 128.
/// * `packed` - Whether it is packed BCD.
/// * `field`  - The field's name, for errors.
///
/// # Returns
///
/// The raw field.
///
/// # Errors
///
/// `OutOfRange` unless the field's digits hold the value.
pub fn wide_bcd_encode(
    v: u128,
    bits: u32,
    packed: bool,
    field: &'static str,
) -> Result<u128> {
    let (width, lead) = bcd_layout(bits, packed);
    let (mut raw, mut rest) = (0u128, v);
    for i in 0..bits / width {
        raw |= (rest % 10) << (i * width);
        rest /= 10;
    }
    if lead {
        raw |= (rest % 10) << (bits - 4);
        rest /= 10;
    }
    // Whatever is left is more than the digits hold.
    if rest != 0 {
        return Err(PacketError::OutOfRange { field });
    }
    Ok(raw)
}

/// Any integer of up to 128 bits, signed or not, as one type, so that
/// integers of different types compare as their values do: a 129-bit two's
/// complement integer of a high part and a low one. Its derived order
/// compares the high part, signed, then the low one, unsigned, which is
/// how two's complement integers order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CmpInt {
    /// -1 for a negative value, else 0: the sign, extended.
    hi: i8,
    /// The low 128 bits.
    lo: u128,
}

/// Makes [`CmpInt`]s of signed integer types.
macro_rules! cmp_int_signed {
    ($($t:ty)*) => {$(
        impl From<$t> for CmpInt {
            /// Gives an integer as a comparable one.
            ///
            /// # Arguments
            ///
            /// * `x` - The integer.
            ///
            /// # Returns
            ///
            /// It.
            fn from(x: $t) -> Self {
                CmpInt {
                    hi: if x < 0 { -1 } else { 0 },
                    lo: i128::from(x) as u128,
                }
            }
        }
    )*};
}

/// Makes [`CmpInt`]s of unsigned integer types.
macro_rules! cmp_int_unsigned {
    ($($t:ty)*) => {$(
        impl From<$t> for CmpInt {
            /// Gives an integer as a comparable one.
            ///
            /// # Arguments
            ///
            /// * `x` - The integer.
            ///
            /// # Returns
            ///
            /// It.
            fn from(x: $t) -> Self {
                CmpInt {
                    hi: 0,
                    lo: u128::from(x),
                }
            }
        }
    )*};
}

cmp_int_signed!(i8 i16 i32 i64 i128);
cmp_int_unsigned!(u8 u16 u32 u64 u128);

/// Compares an unsigned and a signed integer of up to 128 bits, as their
/// values compare.
///
/// # Arguments
///
/// * `a` - The unsigned integer.
/// * `b` - The signed integer.
///
/// # Returns
///
/// How `a` compares with `b`.
pub fn cmp_u128_i128(a: u128, b: i128) -> core::cmp::Ordering {
    CmpInt::from(a).cmp(&CmpInt::from(b))
}

/// Rounds an engineering value to a raw integer field.
///
/// # Arguments
///
/// * `x`     - The engineering value, after any inverse calibrator.
/// * `bits`  - The field's size in bits, 1 to 64.
/// * `enc`   - Its integer encoding.
/// * `field` - The field's name, for errors.
/// * `mode`  - How it is rounded.
///
/// # Returns
///
/// The raw field.
///
/// # Errors
///
/// `OutOfRange` unless the value is finite and the field holds it
/// rounded; for an unsigned field, under every rounding, if it rounds
/// below 0.
pub fn f64_to_int(
    x: f64,
    bits: u32,
    enc: IntEncoding,
    field: &'static str,
    mode: Rounding,
) -> Result<u64> {
    let r = rounded(x, mode);
    if !r.is_finite() || r.abs() >= 18446744073709551616.0 {
        return Err(PacketError::OutOfRange { field });
    }
    if enc == IntEncoding::Unsigned {
        if r < 0.0 {
            return Err(PacketError::OutOfRange { field });
        }
        from_unsigned(r as u64, bits, field)
    } else {
        if r < -9223372036854775808.0 || r >= 9223372036854775808.0 {
            return Err(PacketError::OutOfRange { field });
        }
        from_signed(r as i64, bits, enc, field)
    }
}

/// Rounds a calibrated value to an integer in a range.
///
/// # Arguments
///
/// * `y`     - The value.
/// * `lo`    - The least integer allowed.
/// * `lim`   - The integer just past the greatest allowed.
/// * `field` - The field's name, for errors.
/// * `mode`  - How it is rounded.
///
/// # Returns
///
/// The rounded value, from `lo` up to but not including `lim`.
///
/// # Errors
///
/// `OutOfRange` if the rounded value is outside that range or NaN.
pub fn round_to_int(
    y: f64,
    lo: f64,
    lim: f64,
    field: &'static str,
    mode: Rounding,
) -> Result<f64> {
    let r = rounded(y, mode);
    if r >= lo && r < lim {
        Ok(r)
    } else {
        Err(PacketError::OutOfRange { field })
    }
}

// --- floats ------------------------------------------------------------------

/// Converts the bits of an IEEE single or double to its value.
///
/// # Arguments
///
/// * `raw`  - The bits.
/// * `bits` - 32 for a single, anything else for a double.
///
/// # Returns
///
/// The value as a double.
pub fn float_from_raw(raw: u64, bits: u32) -> f64 {
    if bits == 32 {
        f32::from_bits(raw as u32) as f64
    } else {
        f64::from_bits(raw)
    }
}

/// Converts a value to the bits of an IEEE single or double.
///
/// # Arguments
///
/// * `v`    - The value; for a single it is rounded to the nearest.
/// * `bits` - 32 for a single, anything else for a double.
///
/// # Returns
///
/// The bits, in the low 32 for a single.
pub fn float_to_raw(v: f64, bits: u32) -> u64 {
    if bits == 32 {
        (v as f32).to_bits() as u64
    } else {
        v.to_bits()
    }
}

/// Refuses a finite value that an IEEE 754 encoding would hold as an
/// infinity, as `--resolve-open float-overflow:reject` refuses it
/// (undefined 98): too large for the encoding, it would otherwise round
/// to infinity, and its value would be lost.
///
/// # Arguments
///
/// * `x`     - The value, as it is to be encoded: after any calibrator
///             is inverted.
/// * `bits`  - The IEEE encoding's size in bits.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The value, unchanged.
///
/// # Errors
///
/// `OutOfRange`, if `x` is finite and the encoding holds it as an
/// infinity.
pub fn float_fit(x: f64, bits: u32, field: &'static str) -> Result<f64> {
    if x.is_finite() && ieee_decode(ieee_encode(x, bits), bits).is_infinite() {
        return Err(PacketError::OutOfRange { field });
    }
    Ok(x)
}

/// A floating-point encoding of XTCE's `FloatDataEncoding`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum FloatFormat {
    /// IEEE 754 binary formats: 16, 32, 64, 80 (x87 extended) or 128 bits.
    Ieee,
    /// MIL-STD-1750A: 32 or 48 bits.
    Mil1750a,
    /// DEC (VAX): 32 bits for F_floating, 64 for D_floating.
    Dec,
    /// IBM hexadecimal: 32, 64 or 128 bits.
    Ibm,
    /// TI TMS320C3x: 16, 32 or 40 bits.
    Ti,
}

impl FloatFormat {
    /// Looks up a float encoding by the name the runtimes give it, XTCE's
    /// but for IEEE 754's.
    ///
    /// # Arguments
    ///
    /// * `name` - The name: `IEEE754`, `MILSTD_1750A`, `DEC`, `IBM` or
    ///            `TI`.
    ///
    /// # Returns
    ///
    /// The format, or `None` for a name that is not one.
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "IEEE754" => Self::Ieee,
            "MILSTD_1750A" => Self::Mil1750a,
            "DEC" => Self::Dec,
            "IBM" => Self::Ibm,
            "TI" => Self::Ti,
            _ => return None,
        })
    }
}

/// Shifts an integer right, rounding to the nearest, ties to even.
///
/// # Arguments
///
/// * `m`     - The integer.
/// * `shift` - The bits to shift right; negative shifts left.
///
/// # Returns
///
/// `m / 2**shift` rounded to the nearest integer, ties to even, or
/// `m * 2**-shift` when `shift` is negative.
pub fn round_shift(m: u128, shift: i32) -> u128 {
    round_shift_sticky(m, shift, false)
}

/// Shifts an integer right as [`round_shift`] does, with a sticky bit: a
/// nonzero fraction after the integer, which breaks a tie upwards.
///
/// # Arguments
///
/// * `m`      - The integer.
/// * `shift`  - The bits to shift right; negative shifts left, and the
///              sticky bit is then ignored.
/// * `sticky` - Whether a nonzero fraction follows `m`.
///
/// # Returns
///
/// `m / 2**shift` rounded to the nearest integer, ties to even, or
/// `m * 2**-shift` when `shift` is negative.
pub fn round_shift_sticky(m: u128, shift: i32, sticky: bool) -> u128 {
    if shift <= 0 {
        return m << (-shift) as u32;
    }
    if shift > 128 {
        return 0;
    }
    let (q, r, half) = if shift == 128 {
        (0, m, 1u128 << 127)
    } else {
        (m >> shift, m & ((1u128 << shift) - 1), 1u128 << (shift - 1))
    };
    q + (r > half || (r == half && (sticky || q & 1 == 1))) as u128
}

/// Rounds a sign, integer and power of two to the nearest double.
///
/// # Arguments
///
/// * `neg` - Whether the value is negative.
/// * `m`   - Its magnitude, scaled by `2**-e`.
/// * `e`   - The power of two that scales `m`.
///
/// # Returns
///
/// `(-1)**neg * m * 2**e` rounded to the nearest double, ties to even;
/// infinite when too large.
pub fn to_f64(neg: bool, m: u128, e: i32) -> f64 {
    to_f64_sticky(neg, m, e, false)
}

/// Rounds a sign, integer and power of two to the nearest double, as
/// [`to_f64`] does, with a sticky bit: a nonzero fraction after the
/// integer, which breaks a tie upwards.
///
/// # Arguments
///
/// * `neg`    - Whether the value is negative.
/// * `m`      - Its magnitude, scaled by `2**-e`.
/// * `e`      - The power of two that scales `m`.
/// * `sticky` - Whether a nonzero fraction follows `m`.
///
/// # Returns
///
/// The double; infinite when too large.
pub fn to_f64_sticky(neg: bool, m: u128, e: i32, sticky: bool) -> f64 {
    let sign = if neg { -1.0 } else { 1.0 };
    if m == 0 {
        return 0.0 * sign;
    }
    let top = e + 127 - m.leading_zeros() as i32; // m * 2**e < 2**(top + 1)
    if top > 1023 {
        return f64::INFINITY * sign;
    }
    let mut low = top.max(-1022) - 52;
    let mut q = round_shift_sticky(m, low - e, sticky);
    if q >> 53 != 0 {
        q >>= 1;
        low += 1;
    }
    let bits = if q >> 52 == 0 {
        q as u64 // subnormal
    } else {
        let biased = low + 52 + 1023;
        if biased >= 2047 {
            return f64::INFINITY * sign;
        }
        ((biased as u64) << 52) | (q as u64 & ((1 << 52) - 1))
    };
    f64::from_bits(bits) * sign
}

/// Splits a double into an integer and a power of two.
///
/// # Arguments
///
/// * `x` - The double, finite and nonzero.
///
/// # Returns
///
/// `(m, e, power)`: `|x| == m * 2**e` with `m` of 53 bits, and whether
/// `|x|` is a power of two.
pub fn magnitude(x: f64) -> (u128, i32, bool) {
    let b = x.to_bits();
    let exp = ((b >> 52) & 0x7ff) as i32;
    let frac = (b & ((1 << 52) - 1)) as u128;
    let (mut m, mut e) = if exp == 0 {
        (frac, -1074)
    } else {
        (frac | (1 << 52), exp - 1075)
    };
    let shift = m.leading_zeros() as i32 - 75; // to 53 bits
    m <<= shift;
    e -= shift;
    (m, e, m == 1 << 52)
}

/// Takes the low bits of an integer as a two's complement number.
///
/// # Arguments
///
/// * `raw`  - The integer, in its low `bits` bits.
/// * `bits` - How many bits it has, 1 to 128.
///
/// # Returns
///
/// Its value, the top of the `bits` bits its sign.
pub fn signed(raw: u128, bits: u32) -> i128 {
    let shift = 128 - bits;
    ((raw << shift) as i128) >> shift
}

/// Gives the layout of an IEEE 754 binary format.
///
/// # Arguments
///
/// * `bits` - The format's size: 16, 32, 64, 80, or anything else for
///            128.
///
/// # Returns
///
/// The exponent's bits, the fraction's bits, and whether the integer
/// bit is explicit (x87 extended).
fn ieee_params(bits: u32) -> (u32, u32, bool) {
    match bits {
        16 => (5, 10, false),
        32 => (8, 23, false),
        64 => (11, 52, false),
        80 => (15, 64, true),
        _ => (15, 112, false),
    }
}

/// Decodes an IEEE 754 binary float.
///
/// # Arguments
///
/// * `raw`  - The field's bits.
/// * `bits` - The format's size, as `ieee_params` takes it.
///
/// # Returns
///
/// The value rounded to the nearest double; NaN and infinities are kept.
pub fn ieee_decode(raw: u128, bits: u32) -> f64 {
    let (ebits, fbits, explicit) = ieee_params(bits);
    let neg = (raw >> (bits - 1)) & 1 == 1;
    let exp = ((raw >> fbits) & ((1 << ebits) - 1)) as i32;
    let mut frac = raw & ((1u128 << fbits) - 1);
    let bias = (1 << (ebits - 1)) - 1;
    if exp == (1 << ebits) - 1 {
        if explicit {
            frac &= (1 << 63) - 1;
        }
        if frac != 0 {
            return f64::NAN;
        }
        return if neg {
            f64::NEG_INFINITY
        } else {
            f64::INFINITY
        };
    }
    if explicit {
        return to_f64(neg, frac, exp.max(1) - bias - 63);
    }
    if exp == 0 {
        return to_f64(neg, frac, 1 - bias - fbits as i32);
    }
    to_f64(neg, frac | (1 << fbits), exp - bias - fbits as i32)
}

/// Encodes a double as an IEEE 754 binary float, rounding to the nearest,
/// ties to even.
///
/// # Arguments
///
/// * `x`    - The value.
/// * `bits` - The format's size, as `ieee_params` takes it.
///
/// # Returns
///
/// The field's bits; values too large become infinite, and NaN a quiet
/// NaN.
pub fn ieee_encode(x: f64, bits: u32) -> u128 {
    let (ebits, fbits, explicit) = ieee_params(bits);
    let sign = if x.is_sign_negative() {
        1u128 << (bits - 1)
    } else {
        0
    };
    let top = (1u128 << ebits) - 1;
    let integer = if explicit { 1u128 << 63 } else { 0 };
    if x.is_nan() {
        return sign
            | (top << fbits)
            | integer
            | (1u128 << (fbits - 1 - explicit as u32));
    }
    if x.is_infinite() {
        return sign | (top << fbits) | integer;
    }
    if x == 0.0 {
        return sign;
    }
    let bias = (1i32 << (ebits - 1)) - 1;
    let p = (fbits + !explicit as u32) as i32;
    let (m, e, _) = magnitude(x);
    let mut low = (e + 52).max(1 - bias) - (p - 1);
    let mut q = round_shift(m, low - e);
    if q >> p != 0 {
        q >>= 1;
        low += 1;
    }
    if q >> (p - 1) == 0 {
        return sign | q;
    }
    let biased = (low + p - 1 + bias) as u128;
    if biased >= top {
        return sign | (top << fbits) | integer;
    }
    let f = if explicit { q } else { q - (1u128 << fbits) };
    sign | (biased << fbits) | f
}

/// Decodes a MIL-STD-1750A float.
///
/// # Arguments
///
/// * `raw`  - The field's bits.
/// * `bits` - 32, or anything else for the 48-bit format.
///
/// # Returns
///
/// The value rounded to the nearest double.
pub fn mil1750a_decode(raw: u128, bits: u32) -> f64 {
    let (mant, exp, mbits) = if bits == 32 {
        (raw >> 8, raw & 0xff, 24)
    } else {
        (((raw >> 24) << 16) | (raw & 0xffff), (raw >> 16) & 0xff, 40)
    };
    let mant = signed(mant, mbits);
    let exp = signed(exp, 8) as i32;
    to_f64(mant < 0, mant.unsigned_abs(), exp - (mbits as i32 - 1))
}

/// Encodes a finite double as a MIL-STD-1750A float, rounding to the
/// nearest; values too small to normalize are unnormalized.
///
/// # Arguments
///
/// * `x`     - The value, finite.
/// * `bits`  - 32, or anything else for the 48-bit format.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The field's bits.
///
/// # Errors
///
/// `OutOfRange` if the value is too large for the format.
pub fn mil1750a_encode(x: f64, bits: u32, field: &'static str) -> Result<u128> {
    let mbits = if bits == 32 { 24 } else { 40 };
    let f = mbits - 1;
    if x == 0.0 {
        return Ok(0);
    }
    let (m, e, power) = magnitude(x);
    let top = e + 52;
    let (mant, exp) = if x > 0.0 {
        let mut exp = top + 1;
        let mut mag = round_shift(m, exp - f - e);
        if mag == 1 << f {
            mag >>= 1;
            exp += 1;
        }
        (mag as i128, exp)
    } else {
        // Negative mantissas are normalized to [-1, -1/2).
        let mut exp = if power { top } else { top + 1 };
        let mut mag = round_shift(m, exp - f - e);
        if mag == 1 << (f - 1) {
            mag = 1 << f;
            exp -= 1;
        }
        (-(mag as i128), exp)
    };
    if exp > 127 {
        return Err(PacketError::OutOfRange { field });
    }
    let (mant, exp) = if exp < -128 {
        // Too small to normalize: unnormalized at the smallest exponent.
        let mag = round_shift(m, -128 - f - e) as i128;
        (if x > 0.0 { mag } else { -mag }, -128)
    } else {
        (mant, exp)
    };
    let mant = (mant as u128) & ((1 << mbits) - 1);
    let exp = (exp as u128) & 0xff;
    Ok(if bits == 32 {
        (mant << 8) | exp
    } else {
        ((mant >> 16) << 24) | (exp << 16) | (mant & 0xffff)
    })
}

/// Decodes a DEC (VAX) F_floating or D_floating float.
///
/// # Arguments
///
/// * `raw`   - The field's bits.
/// * `bits`  - 32 for F_floating, anything else for D_floating.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The value rounded to the nearest double.
///
/// # Errors
///
/// `InvalidValue` for a reserved operand (sign set, exponent zero).
pub fn dec_decode(raw: u128, bits: u32, field: &'static str) -> Result<f64> {
    let f = if bits == 32 { 23 } else { 55 };
    let neg = raw >> (bits - 1) == 1;
    let exp = ((raw >> f) & 0xff) as i32;
    if exp == 0 {
        if neg {
            return Err(PacketError::InvalidValue { field }); // reserved
        }
        return Ok(0.0);
    }
    let frac = (raw & ((1 << f) - 1)) | (1 << f);
    Ok(to_f64(neg, frac, exp - 129 - f))
}

/// Encodes a finite double as a DEC (VAX) float, rounding to the
/// nearest; values too small for it become zero.
///
/// # Arguments
///
/// * `x`     - The value, finite.
/// * `bits`  - 32 for F_floating, anything else for D_floating.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The field's bits.
///
/// # Errors
///
/// `OutOfRange` if the value is too large for the format.
pub fn dec_encode(x: f64, bits: u32, field: &'static str) -> Result<u128> {
    let f = if bits == 32 { 23 } else { 55 };
    if x == 0.0 {
        return Ok(0);
    }
    let (m, e, _) = magnitude(x);
    let mut top = e + 52;
    let mut q = round_shift(m, top - f - e);
    if q >> (f + 1) != 0 {
        q >>= 1;
        top += 1;
    }
    let exp = top + 129;
    if exp > 255 {
        return Err(PacketError::OutOfRange { field });
    }
    if exp < 1 {
        return Ok(0);
    }
    let sign = ((x < 0.0) as u128) << (bits - 1);
    Ok(sign | ((exp as u128) << f) | (q - (1 << f)))
}

/// Decodes an IBM hexadecimal float.
///
/// # Arguments
///
/// * `raw`  - The field's bits.
/// * `bits` - The format's size: 32, 64 or 128.
///
/// # Returns
///
/// The value rounded to the nearest double.
pub fn ibm_decode(raw: u128, bits: u32) -> f64 {
    let neg = raw >> (bits - 1) == 1;
    let hi = if bits == 128 { raw >> 64 } else { raw };
    let exp = ((hi >> (bits.min(64) - 8)) & 0x7f) as i32;
    let (frac, f) = if bits == 128 {
        let m56 = (1u128 << 56) - 1;
        (((hi & m56) << 56) | (raw & m56), 112)
    } else {
        (raw & ((1 << (bits - 8)) - 1), bits as i32 - 8)
    };
    to_f64(neg, frac, 4 * (exp - 64) - f)
}

/// Encodes a finite double as an IBM hexadecimal float, rounding to the
/// nearest; values too small to normalize are unnormalized.
///
/// # Arguments
///
/// * `x`     - The value, finite.
/// * `bits`  - The format's size: 32, 64 or 128.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The field's bits.
///
/// # Errors
///
/// `OutOfRange` if the value is too large for the format.
pub fn ibm_encode(x: f64, bits: u32, field: &'static str) -> Result<u128> {
    let f = if bits == 128 { 112 } else { bits as i32 - 8 };
    if x == 0.0 {
        return Ok(0);
    }
    let (m, e, _) = magnitude(x);
    let mut h = (e + 52).div_euclid(4) + 1;
    let mut q = round_shift(m, 4 * h - f - e);
    if q >> f != 0 {
        q >>= 4;
        h += 1;
    }
    let mut exp = h + 64;
    if exp > 127 {
        return Err(PacketError::OutOfRange { field });
    }
    if exp < 0 {
        // Too small to normalize: unnormalized at the smallest exponent.
        exp = 0;
        q = round_shift(m, -256 - f - e);
    }
    let sign = (x < 0.0) as u128;
    if bits != 128 {
        return Ok((sign << (bits - 1)) | ((exp as u128) << f) | q);
    }
    // The low half has the sign, and a characteristic 14 less (modulo 128).
    let m56 = (1u128 << 56) - 1;
    let hi = (sign << 63) | ((exp as u128) << 56) | (q >> 56);
    let lo = (sign << 63) | ((((exp - 14) & 0x7f) as u128) << 56) | (q & m56);
    Ok((hi << 64) | lo)
}

/// Gives the layout of a TI TMS320C3x float.
///
/// # Arguments
///
/// * `bits` - The format's size: 16, 32, or anything else for 40.
///
/// # Returns
///
/// The exponent's bits and the fraction's bits.
fn ti_params(bits: u32) -> (u32, u32) {
    match bits {
        16 => (4, 11),
        32 => (8, 23),
        _ => (8, 31),
    }
}

/// Decodes a TI TMS320C3x float.
///
/// # Arguments
///
/// * `raw`  - The field's bits.
/// * `bits` - The format's size, as `ti_params` takes it.
///
/// # Returns
///
/// The value rounded to the nearest double; the least exponent is zero.
pub fn ti_decode(raw: u128, bits: u32) -> f64 {
    let (ebits, f) = ti_params(bits);
    let exp = signed(raw >> (f + 1), ebits) as i32;
    if exp == -(1 << (ebits - 1)) {
        return 0.0;
    }
    let frac = raw & ((1 << f) - 1);
    if (raw >> f) & 1 == 1 {
        to_f64(true, (2u128 << f) - frac, exp - f as i32)
    } else {
        to_f64(false, (1u128 << f) | frac, exp - f as i32)
    }
}

/// Encodes a finite double as a TI TMS320C3x float, rounding to the
/// nearest; values too small for it become zero.
///
/// # Arguments
///
/// * `x`     - The value, finite.
/// * `bits`  - The format's size, as `ti_params` takes it.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The field's bits.
///
/// # Errors
///
/// `OutOfRange` if the value is too large for the format.
pub fn ti_encode(x: f64, bits: u32, field: &'static str) -> Result<u128> {
    let (ebits, f) = ti_params(bits);
    let lo = -(1i32 << (ebits - 1)); // the exponent of zero
    let emask = (1u128 << ebits) - 1;
    let zero = ((lo as u128) & emask) << (f + 1);
    if x == 0.0 {
        return Ok(zero);
    }
    let (m, e, power) = magnitude(x);
    let top = e + 52;
    let fi = f as i32;
    let (sign, frac, exp) = if x > 0.0 {
        let mut exp = top;
        let mut q = round_shift(m, exp - fi - e);
        if q >> (f + 1) != 0 {
            q >>= 1;
            exp += 1;
        }
        (0u128, q - (1 << f), exp)
    } else {
        // |x| / 2**exp is in (1, 2]: x == (-2 + frac) * 2**exp.
        let mut exp = if power { top - 1 } else { top };
        let mut q = round_shift(m, exp - fi - e);
        if q == 1 << f {
            exp -= 1;
            q = 2 << f;
        }
        (1u128, (2u128 << f) - q, exp)
    };
    if exp > -lo - 1 {
        return Err(PacketError::OutOfRange { field });
    }
    if exp <= lo {
        return Ok(zero);
    }
    Ok((((exp as u128) & emask) << (f + 1)) | (sign << f) | frac)
}

/// Decodes a float field, rounding to the nearest double.
///
/// # Arguments
///
/// * `fmt`   - The field's float format.
/// * `bits`  - The field's size in bits, one the format has.
/// * `raw`   - The field's bits.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The field's value.
///
/// # Errors
///
/// `InvalidValue` for a DEC reserved operand; `OutOfRange` for a finite
/// value of an IEEE format wider than a double (80 or 128 bits) beyond a
/// double's range, which a double would hold as an infinity: tcs-xtce
/// holds every float in a double, a limitation of its own. An infinity
/// or NaN in the field is decoded as it is.
pub fn float_decode(
    fmt: FloatFormat,
    bits: u32,
    raw: u128,
    field: &'static str,
) -> Result<f64> {
    Ok(match fmt {
        FloatFormat::Ieee => {
            let x = ieee_decode(raw, bits);
            let (ebits, fbits, _) = ieee_params(bits);
            let special =
                (raw >> fbits) & ((1 << ebits) - 1) == (1 << ebits) - 1;
            if x.is_infinite() && !special {
                return Err(PacketError::OutOfRange { field });
            }
            x
        }
        FloatFormat::Mil1750a => mil1750a_decode(raw, bits),
        FloatFormat::Dec => return dec_decode(raw, bits, field),
        FloatFormat::Ibm => ibm_decode(raw, bits),
        FloatFormat::Ti => ti_decode(raw, bits),
    })
}

/// Encodes the float field nearest a value (ties to even), as
/// [`float_decode`] reads it.  IEEE formats overflow to infinity; the
/// others, which have no infinity or NaN, encode values too small for
/// them as zero.
///
/// # Arguments
///
/// * `fmt`   - The field's float format.
/// * `bits`  - The field's size in bits, one the format has.
/// * `x`     - The value.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The field's bits.
///
/// # Errors
///
/// `OutOfRange`, for formats other than IEEE, for infinities, NaN and
/// values too large for the format.
pub fn float_encode(
    fmt: FloatFormat,
    bits: u32,
    x: f64,
    field: &'static str,
) -> Result<u128> {
    if fmt == FloatFormat::Ieee {
        return Ok(ieee_encode(x, bits));
    }
    if !x.is_finite() {
        return Err(PacketError::OutOfRange { field });
    }
    match fmt {
        FloatFormat::Mil1750a => mil1750a_encode(x, bits, field),
        FloatFormat::Dec => dec_encode(x, bits, field),
        FloatFormat::Ibm => ibm_encode(x, bits, field),
        _ => ti_encode(x, bits, field),
    }
}

// --- calibrators -------------------------------------------------------------

/// Evaluates a polynomial calibrator.
///
/// # Arguments
///
/// * `x`     - The value to calibrate.
/// * `terms` - The polynomial as (coefficient, exponent) terms.
///
/// # Returns
///
/// The sum of the terms at `x`.
pub fn polynomial(x: f64, terms: &[(f64, i32)]) -> f64 {
    polynomial_of(x, terms, |&t| t)
}

/// Evaluates a polynomial calibrator, as [`polynomial`] does, on terms of
/// any type: the C interface's are C structs.
///
/// # Arguments
///
/// * `x`     - The raw value.
/// * `terms` - The terms.
/// * `term`  - Gives a term's coefficient and exponent.
///
/// # Returns
///
/// The calibrated value.
pub fn polynomial_of<T>(
    x: f64,
    terms: &[T],
    term: impl Fn(&T) -> (f64, i32),
) -> f64 {
    polynomial_in(&math::LIBM, x, terms, term)
}

/// Evaluates a polynomial calibrator with one library's powers.
///
/// # Arguments
///
/// * `lib`   - The library.
/// * `x`     - The raw value.
/// * `terms` - The terms.
/// * `term`  - Gives a term's coefficient and exponent.
///
/// # Returns
///
/// The calibrated value.
fn polynomial_in<T>(
    lib: &math::Library,
    x: f64,
    terms: &[T],
    term: impl Fn(&T) -> (f64, i32),
) -> f64 {
    let mut y = 0.0;
    for (c, e) in terms.iter().map(term) {
        y += match e {
            0 => c,
            1 => c * x,
            _ => c * (lib.pow)(x, e as f64),
        };
    }
    y
}

/// Evaluates a polynomial calibrator, as [`polynomial`] does, but with
/// CORE-MATH's powers, correctly rounded. It is there only with the
/// coremath-c feature, so that Rust code generated with `--resolve-open
/// calibration-precision:correctly-rounded`, which calls it, fails to
/// build without the feature rather than calibrating with libm's.
///
/// # Arguments
///
/// * `x`     - The value to calibrate.
/// * `terms` - The polynomial as (coefficient, exponent) terms.
///
/// # Returns
///
/// The sum of the terms at `x`.
#[cfg(feature = "coremath-c")]
pub fn correctly_rounded_polynomial(x: f64, terms: &[(f64, i32)]) -> f64 {
    correctly_rounded_polynomial_of(x, terms, |&t| t)
}

/// Evaluates a polynomial calibrator, as [`correctly_rounded_polynomial`]
/// does, on terms of any type: the C interface's are C structs.
///
/// # Arguments
///
/// * `x`     - The raw value.
/// * `terms` - The terms.
/// * `term`  - Gives a term's coefficient and exponent.
///
/// # Returns
///
/// The calibrated value.
#[cfg(feature = "coremath-c")]
pub fn correctly_rounded_polynomial_of<T>(
    x: f64,
    terms: &[T],
    term: impl Fn(&T) -> (f64, i32),
) -> f64 {
    polynomial_in(&math::CORE_MATH, x, terms, term)
}

/// Tells whether a polynomial term needs an elementary function, a power,
/// to be calibrated, as a term of any exponent but 0 and 1 does: which
/// library computes it is `--resolve-open calibration-precision`'s
/// choice.
///
/// # Arguments
///
/// * `exponent` - The term's exponent.
///
/// # Returns
///
/// Whether it does.
pub fn term_is_elementary(exponent: i64) -> bool {
    !(0..=1).contains(&exponent)
}

/// Inverts a polynomial calibrator of degree one.
pub fn polynomial_inverse(y: f64, intercept: f64, slope: f64) -> f64 {
    (y - intercept) / slope
}

pub fn lerp(x: f64, (x0, y0): (f64, f64), (x1, y1): (f64, f64)) -> f64 {
    y0 + (x - x0) * (y1 - y0) / (x1 - x0)
}

/// Evaluates a spline calibrator of order 0 or 1.
///
/// # Arguments
///
/// * `x`           - The raw value.
/// * `points`      - The (raw, calibrated) points, sorted by raw.
/// * `order`       - 0 for steps, anything else for straight lines.
/// * `extrapolate` - Whether values outside the points extend the first
///                   or last segment.
/// * `field`       - The field's name, for errors.
///
/// # Returns
///
/// The calibrated value.
///
/// # Errors
///
/// `Calibration` if `x` is outside the points and `extrapolate` is
/// false.
///
/// # Panics
///
/// Can panic if `points` has fewer than two points, which XTCE does not
/// allow.
pub fn spline(
    x: f64,
    points: &[(f64, f64)],
    order: u32,
    extrapolate: bool,
    field: &'static str,
) -> Result<f64> {
    spline_of(x, points, |&p| p, order, extrapolate, field)
}

/// Evaluates a spline calibrator, as [`spline`] does, on points of any
/// type: the C interface's are C structs.
///
/// # Arguments
///
/// * `x`           - The raw value.
/// * `pts`         - The points, at least two, by increasing raw value;
///                   of two at one raw value, the later applies from that
///                   value on (`--resolve-open spline-point-order:step`;
///                   [`spline_step_above_of`] gives `step-above`), but
///                   not at an end when `extrapolate` is true.
/// * `point`       - Gives a point's raw and calibrated values.
/// * `order`       - The spline's order, 0 or 1.
/// * `extrapolate` - Whether to extrapolate beyond the points.
/// * `field`       - The field's name, for errors.
///
/// # Returns
///
/// The calibrated value.
///
/// # Errors
///
/// `Calibration` if `x` is outside the points and `extrapolate` is false.
pub fn spline_of<T>(
    x: f64,
    pts: &[T],
    point: impl Fn(&T) -> (f64, f64),
    order: u32,
    extrapolate: bool,
    field: &'static str,
) -> Result<f64> {
    let p = |k: usize| point(&pts[k]);
    let n = pts.len();
    let (first, last) = (p(0), p(n - 1));
    if x < first.0 || x > last.0 {
        if !extrapolate {
            return Err(PacketError::Calibration { field });
        }
        if order == 0 {
            return Ok(if x < first.0 { first.1 } else { last.1 });
        }
        return Ok(if x < first.0 {
            lerp(x, first, p(1))
        } else {
            lerp(x, p(n - 2), last)
        });
    }
    for i in 0..n - 1 {
        if x < p(i + 1).0 {
            return Ok(if order == 0 {
                p(i).1
            } else {
                lerp(x, p(i), p(i + 1))
            });
        }
    }
    Ok(last.1)
}

/// Evaluates a spline calibrator, as [`spline`] does, but where points
/// share a raw value, the earliest of them gives the value at that raw
/// value, and the latest applies only above it (`--resolve-open
/// spline-point-order:step-above`): points (0, 0), (10, 5), (10, 20) and
/// (20, 30) of order 1 give raw 10 the value 5 and raw 11 the value 21.
///
/// # Arguments
///
/// * `x`           - The raw value.
/// * `points`      - The (raw, calibrated) points, at least two, sorted
///                   stably by raw value.
/// * `order`       - The spline's order, 0 or 1.
/// * `extrapolate` - Whether to extrapolate beyond the points.
/// * `field`       - The field's name, for errors.
///
/// # Returns
///
/// The calibrated value.
///
/// # Errors
///
/// `Calibration` if `x` is outside the points and `extrapolate` is
/// false.
///
/// # Panics
///
/// Can panic if `points` has fewer than two points, which XTCE does not
/// allow.
pub fn spline_step_above(
    x: f64,
    points: &[(f64, f64)],
    order: u32,
    extrapolate: bool,
    field: &'static str,
) -> Result<f64> {
    spline_step_above_of(x, points, |&p| p, order, extrapolate, field)
}

/// Evaluates a spline calibrator, as [`spline_step_above`] does, on
/// points of any type: the C interface's are C structs.
///
/// # Arguments
///
/// * `x`           - The raw value.
/// * `pts`         - The points, at least two, sorted stably by raw
///                   value.
/// * `point`       - Gives a point's raw and calibrated values.
/// * `order`       - The spline's order, 0 or 1.
/// * `extrapolate` - Whether to extrapolate beyond the points.
/// * `field`       - The field's name, for errors.
///
/// # Returns
///
/// The calibrated value.
///
/// # Errors
///
/// `Calibration` if `x` is outside the points and `extrapolate` is false.
pub fn spline_step_above_of<T>(
    x: f64,
    pts: &[T],
    point: impl Fn(&T) -> (f64, f64),
    order: u32,
    extrapolate: bool,
    field: &'static str,
) -> Result<f64> {
    // The first of two points at x is the earliest point there, as the
    // points are sorted stably.
    let shared = pts.windows(2).find_map(|w| {
        let (a, b) = (point(&w[0]), point(&w[1]));
        (a.0 == x && b.0 == x).then_some(a.1)
    });
    match shared {
        Some(y) => Ok(y),
        None => spline_of(x, pts, point, order, extrapolate, field),
    }
}

/// Evaluates a spline whose segments have their own orders: the segment
/// from point `i` has order `orders[i]`, and one of order k interpolates
/// through k + 1 points, starting at point `i` or as close after it as
/// the points allow.  Outside the points, the first or last segment
/// extrapolates.
///
/// # Arguments
///
/// * `x`           - The raw value.
/// * `points`      - The (raw, calibrated) points, sorted by raw.
/// * `orders`      - The order of the segment from each point.
/// * `extrapolate` - Whether values outside the points are allowed.
/// * `field`       - The field's name, for errors.
///
/// # Returns
///
/// The calibrated value.
///
/// # Errors
///
/// `Calibration` if `x` is outside the points and `extrapolate` is
/// false.
///
/// # Panics
///
/// Can panic if `points` has fewer than two points, which XTCE does not
/// allow.
pub fn spline_orders(
    x: f64,
    points: &[(f64, f64)],
    orders: &[u32],
    extrapolate: bool,
    field: &'static str,
) -> Result<f64> {
    spline_orders_of(x, points, |&p| p, orders, extrapolate, field)
}

/// Evaluates a spline whose segments have their own orders, as
/// [`spline_orders`] does, on points of any type.
///
/// # Arguments
///
/// * `x`           - The raw value.
/// * `pts`         - The points, sorted by raw value.
/// * `point`       - Gives a point's raw and calibrated values.
/// * `orders`      - The order of the segment from each point.
/// * `extrapolate` - Whether values outside the points are allowed.
/// * `field`       - The field's name, for errors.
///
/// # Returns
///
/// The calibrated value.
///
/// # Errors
///
/// `Calibration` if `x` is outside the points and `extrapolate` is false.
pub fn spline_orders_of<T>(
    x: f64,
    pts: &[T],
    point: impl Fn(&T) -> (f64, f64),
    orders: &[u32],
    extrapolate: bool,
    field: &'static str,
) -> Result<f64> {
    let p = |k: usize| point(&pts[k]);
    let n = pts.len();
    if (x < p(0).0 || x > p(n - 1).0) && !extrapolate {
        return Err(PacketError::Calibration { field });
    }
    let mut i = 0;
    while i + 2 < n && x >= p(i + 1).0 {
        i += 1;
    }
    let k = orders[i] as usize;
    if k == 0 {
        return Ok(if x >= p(n - 1).0 { p(n - 1).1 } else { p(i).1 });
    }
    let k = k.min(n - 1);
    let j = i.min(n - 1 - k);
    let mut y = 0.0;
    for m in j..=j + k {
        let mut t = p(m).1;
        for q in j..=j + k {
            if q != m {
                t *= (x - p(q).0) / (p(m).0 - p(q).0);
            }
        }
        y += t;
    }
    Ok(y)
}

/// An operator of a MathOperationCalibrator, for [`math`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum MathOperator {
    Div,
    Mod,
    Pow,
    RevPow,
    Ln,
    Log10,
    Exp,
    Inv,
    Factorial,
    Tan,
    Cos,
    Sin,
    Atan,
    Atan2,
    Acos,
    Asin,
    Tanh,
    Cosh,
    Sinh,
    Atanh,
    Acosh,
    Asinh,
    Shl,
    Shr,
    BitAnd,
    BitOr,
    BitXor,
    BitNot,
    And,
    Or,
    Not,
    Abs,
    EuclidDiv,
    Trunc,
    Gt,
    Ge,
    Lt,
    Le,
    Eq,
    Ne,
    Min,
    Max,
    /// `%` read as truncated (`--resolve-open modulo-sign:truncated`), as
    /// C's `fmod`: the remainder takes the sign of the dividend. `Mod`
    /// is `%` read as floored, taking the sign of the divisor.
    Rem,
    /// `+`, which the generated code writes as plain arithmetic except
    /// where it checks for undefined operations.
    Add,
    /// `-`, as `+` is written.
    Sub,
    /// `*`, as `+` is written.
    Mul,
}

impl MathOperator {
    /// Tells whether the operator is an elementary function, which
    /// [`math`] computes with libm and `correctly_rounded`, built with the
    /// `coremath-c` feature, with CORE-MATH.
    ///
    /// # Returns
    ///
    /// Whether it is.
    pub fn is_elementary(self) -> bool {
        use MathOperator::*;
        matches!(
            self,
            Pow | RevPow
                | Ln
                | Log10
                | Exp
                | Tan
                | Cos
                | Sin
                | Atan
                | Atan2
                | Acos
                | Asin
                | Tanh
                | Cosh
                | Sinh
                | Atanh
                | Acosh
                | Asinh
        )
    }

    /// Looks up a MathOperationCalibrator operator by its XTCE symbol, or
    /// `rem`, the name tcs-xtce gives `%` read as truncated.
    ///
    /// # Arguments
    ///
    /// * `name` - The symbol, such as `y^x`.
    ///
    /// # Returns
    ///
    /// The operator, or `None` for a symbol that is not one.
    pub fn from_name(name: &str) -> Option<Self> {
        use MathOperator::*;
        Some(match name {
            "/" => Div,
            "%" => Mod,
            "^" => Pow,
            "y^x" => RevPow,
            "ln" => Ln,
            "log" => Log10,
            "e^x" => Exp,
            "1/x" => Inv,
            "x!" => Factorial,
            "tan" => Tan,
            "cos" => Cos,
            "sin" => Sin,
            "atan" => Atan,
            "atan2" => Atan2,
            "acos" => Acos,
            "asin" => Asin,
            "tanh" => Tanh,
            "cosh" => Cosh,
            "sinh" => Sinh,
            "atanh" => Atanh,
            "acosh" => Acosh,
            "asinh" => Asinh,
            "<<" => Shl,
            ">>" => Shr,
            "&" => BitAnd,
            "|" => BitOr,
            "xor" => BitXor,
            "~" => BitNot,
            "&&" => And,
            "||" => Or,
            "!" => Not,
            "abs" => Abs,
            "div" => EuclidDiv,
            "int" => Trunc,
            ">" => Gt,
            ">=" => Ge,
            "<" => Lt,
            "<=" => Le,
            "==" => Eq,
            "!=" => Ne,
            "min" => Min,
            "max" => Max,
            "rem" => Rem,
            "+" => Add,
            "-" => Sub,
            "*" => Mul,
            _ => return None,
        })
    }
}

use crate::math;

/// Truncates a double to a 64-bit integer.
///
/// # Arguments
///
/// * `x` - The double.
///
/// # Returns
///
/// `x` truncated, or `None` if it is not finite or an i64 can't hold it.
pub fn to_i64(x: f64) -> Option<i64> {
    if x.is_finite()
        && (-9223372036854775808.0..9223372036854775808.0).contains(&x)
    {
        Some(math::trunc(x) as i64)
    } else {
        None
    }
}

/// Converts a boolean to the double a calibrator uses for it.
///
/// # Arguments
///
/// * `b` - The boolean.
///
/// # Returns
///
/// 1.0 for true, 0.0 for false.
fn truth(b: bool) -> f64 {
    if b {
        1.0
    } else {
        0.0
    }
}

/// Applies a MathOperationCalibrator operator, identically in every
/// runtime.  `+`, `-` and `*` are written as plain arithmetic.
///
/// # Arguments
///
/// * `op` - The operator.
/// * `a`  - The first operand.
/// * `b`  - The second operand, ignored by unary operators.
///
/// # Returns
///
/// The result; NaN where the operation has no value (such as a
/// bitwise operator on a value an i64 can't hold).
pub fn math(op: MathOperator, a: f64, b: f64) -> f64 {
    use MathOperator::*;
    match op {
        Add => a + b,
        Sub => a - b,
        Mul => a * b,
        Div => a / b,
        Mod => {
            let mut m = if b != 0.0 && a.is_finite() {
                a % b
            } else {
                f64::NAN
            };
            if m != 0.0 && (m < 0.0) != (b < 0.0) {
                m += b;
            }
            m
        }
        Rem => {
            if b != 0.0 && a.is_finite() {
                a % b
            } else {
                f64::NAN
            }
        }
        EuclidDiv => {
            if b == 0.0 || !a.is_finite() || !b.is_finite() {
                return f64::NAN;
            }
            let mut r = a % b;
            if r < 0.0 {
                r += b.abs();
            }
            math::round((a - r) / b)
        }
        Inv => 1.0 / a,
        Factorial => {
            if a.is_nan() || a < 0.0 || a != math::floor(a) {
                return f64::NAN;
            }
            if a > 170.0 {
                return f64::INFINITY;
            }
            let mut r = 1.0;
            for i in 2..=(a as u32) {
                r *= i as f64;
            }
            r
        }
        Abs => a.abs(),
        Trunc => math::trunc(a),
        Not => truth(a == 0.0),
        And => truth(a != 0.0 && b != 0.0),
        Or => truth(a != 0.0 || b != 0.0),
        Gt => truth(a > b),
        Ge => truth(a >= b),
        Lt => truth(a < b),
        Le => truth(a <= b),
        Eq => truth(a == b),
        Ne => truth(a != b),
        Min => {
            if b < a {
                b
            } else {
                a
            }
        }
        Max => {
            if b > a {
                b
            } else {
                a
            }
        }
        BitNot => to_i64(a).map_or(f64::NAN, |i| !i as f64),
        _ if op.is_elementary() => elementary_in(&math::LIBM, op, a, b),
        _ => match (to_i64(a), to_i64(b)) {
            (Some(i), Some(j)) => match op {
                Shl | Shr if !(0..64).contains(&j) => f64::NAN,
                Shl => i.wrapping_shl(j as u32) as f64,
                Shr => (i >> j) as f64,
                BitAnd => (i & j) as f64,
                BitOr => (i | j) as f64,
                _ => (i ^ j) as f64,
            },
            _ => f64::NAN,
        },
    }
}

/// Applies an elementary function -- a power, a logarithm, a
/// trigonometric or hyperbolic function -- with one library's functions.
///
/// # Arguments
///
/// * `lib` - The library.
/// * `op`  - The operator, one [`MathOperator::is_elementary`] accepts.
/// * `a`   - The first operand.
/// * `b`   - The second operand, ignored by unary operators.
///
/// # Returns
///
/// The result; NaN for any other operator.
fn elementary_in(lib: &math::Library, op: MathOperator, a: f64, b: f64) -> f64 {
    use MathOperator::*;
    match op {
        Pow => (lib.pow)(a, b),
        RevPow => (lib.pow)(b, a),
        Ln => (lib.log)(a),
        Log10 => (lib.log10)(a),
        Exp => (lib.exp)(a),
        Tan => (lib.tan)(a),
        Cos => (lib.cos)(a),
        Sin => (lib.sin)(a),
        Atan => (lib.atan)(a),
        Atan2 => (lib.atan2)(b, a),
        Acos => (lib.acos)(a),
        Asin => (lib.asin)(a),
        Tanh => (lib.tanh)(a),
        Cosh => (lib.cosh)(a),
        Sinh => (lib.sinh)(a),
        Atanh => (lib.atanh)(a),
        Acosh => (lib.acosh)(a),
        Asinh => (lib.asinh)(a),
        _ => f64::NAN,
    }
}

/// Applies a MathOperationCalibrator operator, as [`math`] does, but
/// computing an elementary function with CORE-MATH, correctly rounded. It
/// is there only with the coremath-c feature, so that Rust code generated
/// with `--resolve-open calibration-precision:correctly-rounded`, which
/// calls it, fails to build without the feature rather than calibrating
/// with libm's.
///
/// # Arguments
///
/// * `op` - The operator.
/// * `a`  - The first operand.
/// * `b`  - The second operand, ignored by unary operators.
///
/// # Returns
///
/// The result; NaN where the operation has no value.
#[cfg(feature = "coremath-c")]
pub fn correctly_rounded(op: MathOperator, a: f64, b: f64) -> f64 {
    if op.is_elementary() {
        elementary_in(&math::CORE_MATH, op, a, b)
    } else {
        math(op, a, b)
    }
}

/// Declares each way a MathOperation's operation can be undefined, as a
/// constant of [`undefined_operation`] holding its text, and
/// [`UNDEFINED_OPERATIONS`] and [`UNDEFINED_OPERATIONS_NUL`] listing them.
macro_rules! undefined_operations {
    ($($(#[$doc:meta])* $name:ident = $text:literal,)*) => {
        /// The ways an operation of a MathOperation can be undefined
        /// (undefined 47), each naming the operator and the operand at
        /// fault, as [`PacketError::Undefined`] gives them.
        pub mod undefined_operation {
            $($(#[$doc])* pub const $name: &str = $text;)*
        }

        /// Every one of [`undefined_operation`]'s texts.
        pub const UNDEFINED_OPERATIONS: &[&str] = &[$($text),*];

        /// The same texts, each ending in a NUL, as C reads them.
        pub const UNDEFINED_OPERATIONS_NUL: &[&str] =
            &[$(concat!($text, "\0")),*];
    };
}

undefined_operations! {
    /// `/` by 0.
    DIV_ZERO = "/ with a divisor, x2, of 0",
    /// `/` of an infinity by an infinity.
    DIV_INFINITE = "/ of an infinity, x1, by an infinity, x2",
    /// `%` by 0.
    MOD_ZERO = "% with a divisor, x2, of 0",
    /// `%` of an infinity.
    MOD_INFINITE = "% of an infinity, x1",
    /// `div` by 0.
    EUCLID_ZERO = "div with a divisor, x2, of 0",
    /// `div` with an infinite operand.
    EUCLID_INFINITE = "div with an infinite operand, x1 or x2",
    /// `^` or `y^x` of a number below 0 to a power that isn't whole.
    POW_IMAGINARY = "^ or y^x of a base below 0 to a power that isn't a \
                     whole number, whose result is imaginary",
    /// `^` or `y^x` of 0 to a power below 0.
    POW_ZERO = "^ or y^x of a base of 0 to a power below 0",
    /// `ln` of 0 or a number below 0.
    LN_DOMAIN = "ln of x, 0 or below",
    /// `log` of 0 or a number below 0.
    LOG_DOMAIN = "log of x, 0 or below",
    /// `1/x` of 0.
    INV_ZERO = "1/x of x, 0",
    /// `1/x` of a number below 0, which the schema calls undefined.
    INV_NEGATIVE = "1/x of x below 0, which the XTCE schema calls \
                    undefined",
    /// `x!` of a number below 0 or not whole.
    FACTORIAL_DOMAIN = "x! of x below 0 or not a whole number",
    /// `atan2` of two zeros.
    ATAN2_ZEROS = "atan2 with x1 and x2 both 0",
    /// `atanh` of -1, 1 or a number outside them.
    ATANH_DOMAIN = "atanh of x, -1, 1 or outside them",
    /// `acosh` of a number below 1.
    ACOSH_DOMAIN = "acosh of x below 1",
    /// `acos` or `asin` of a number outside -1 to 1.
    ARC_DOMAIN = "acos or asin of x below -1 or above 1",
    /// `sin`, `cos` or `tan` of an infinity.
    TRIG_INFINITE = "sin, cos or tan of x, an infinity",
    /// `+` of infinities of opposite signs.
    ADD_INFINITIES = "+ of infinities of opposite signs, x1 and x2",
    /// `-` of infinities of one sign.
    SUB_INFINITIES = "- of infinities of one sign, x1 and x2",
    /// `*` of 0 and an infinity.
    MUL_ZERO_INFINITE = "* of 0 and an infinity, x1 and x2",
    /// A bitwise operator on a number a 64-bit integer can't hold, or a
    /// shift by a count outside 0 to 63.
    BITWISE_RANGE = "a bitwise operator on x1 or x2 that a 64-bit integer \
                     can't hold, or a shift by a count, x2, below 0 or \
                     above 63",
    /// Any other operation that gives NaN from operands that aren't.
    OTHER = "an operation that gives no number for x1 and x2",
}

/// Says whether, and how, an operation of a MathOperation is undefined
/// (undefined 47): where the XTCE schema calls it so, or where IEEE 754
/// signals an invalid operation or a division by zero. An operand that is
/// already NaN isn't counted, and neither is an overflow.
///
/// # Arguments
///
/// * `op` - The operator.
/// * `a`  - The first operand, x1.
/// * `b`  - The second operand, x2, 0.0 for one that takes one.
/// * `r`  - The result [`math`] or `correctly_rounded` gave.
///
/// # Returns
///
/// One of [`UNDEFINED_OPERATIONS`], or `None` where it is defined.
pub fn undefined(
    op: MathOperator,
    a: f64,
    b: f64,
    r: f64,
) -> Option<&'static str> {
    use undefined_operation as u;
    use MathOperator::*;
    if a.is_nan() || b.is_nan() {
        return None;
    }
    let nan = r.is_nan();
    Some(match op {
        Div if b == 0.0 => u::DIV_ZERO,
        Div if nan => u::DIV_INFINITE,
        Mod | Rem if b == 0.0 => u::MOD_ZERO,
        Mod | Rem if nan => u::MOD_INFINITE,
        EuclidDiv if b == 0.0 => u::EUCLID_ZERO,
        EuclidDiv if nan => u::EUCLID_INFINITE,
        Pow if a == 0.0 && b < 0.0 => u::POW_ZERO,
        RevPow if b == 0.0 && a < 0.0 => u::POW_ZERO,
        Pow | RevPow if nan => u::POW_IMAGINARY,
        Ln if a <= 0.0 => u::LN_DOMAIN,
        Log10 if a <= 0.0 => u::LOG_DOMAIN,
        Inv if a == 0.0 => u::INV_ZERO,
        Inv if a < 0.0 => u::INV_NEGATIVE,
        Factorial if nan => u::FACTORIAL_DOMAIN,
        Atan2 if a == 0.0 && b == 0.0 => u::ATAN2_ZEROS,
        Atanh if a.abs() >= 1.0 => u::ATANH_DOMAIN,
        Acosh if a < 1.0 => u::ACOSH_DOMAIN,
        Acos | Asin if nan => u::ARC_DOMAIN,
        Sin | Cos | Tan if nan => u::TRIG_INFINITE,
        Add if nan => u::ADD_INFINITIES,
        Sub if nan => u::SUB_INFINITIES,
        Mul if nan => u::MUL_ZERO_INFINITE,
        Shl | Shr | BitAnd | BitOr | BitXor | BitNot if nan => u::BITWISE_RANGE,
        _ if nan => u::OTHER,
        _ => return None,
    })
}

/// Gives the result of an operation, or fails where it is undefined, as
/// `--resolve-open undefined-arithmetic:runtime-error` asks.
///
/// # Arguments
///
/// * `op`    - The operator.
/// * `a`     - The first operand.
/// * `b`     - The second operand, 0.0 for one that takes one.
/// * `r`     - The result.
/// * `field` - The field or algorithm, for the error.
///
/// # Returns
///
/// `r`.
///
/// # Errors
///
/// `Undefined`, if [`undefined`] says the operation is.
pub fn defined(
    op: MathOperator,
    a: f64,
    b: f64,
    r: f64,
    field: &'static str,
) -> Result<f64> {
    match undefined(op, a, b, r) {
        Some(operation) => Err(PacketError::Undefined { field, operation }),
        None => Ok(r),
    }
}

/// Applies a MathOperationCalibrator operator, as [`math`] does, but fails
/// where the operation is undefined, as `--resolve-open
/// undefined-arithmetic:runtime-error` asks.
///
/// # Arguments
///
/// * `op`    - The operator.
/// * `a`     - The first operand.
/// * `b`     - The second operand, 0.0 for one that takes one.
/// * `field` - The field or algorithm, for the error.
///
/// # Returns
///
/// The result.
///
/// # Errors
///
/// `Undefined`, where the operation is.
pub fn math_defined(
    op: MathOperator,
    a: f64,
    b: f64,
    field: &'static str,
) -> Result<f64> {
    defined(op, a, b, math(op, a, b), field)
}

/// Applies a MathOperationCalibrator operator, as `correctly_rounded`
/// does, but fails where the operation is undefined, as [`math_defined`]
/// does: only with the coremath-c feature.
///
/// # Arguments
///
/// * `op`    - The operator.
/// * `a`     - The first operand.
/// * `b`     - The second operand, 0.0 for one that takes one.
/// * `field` - The field or algorithm, for the error.
///
/// # Returns
///
/// The result.
///
/// # Errors
///
/// `Undefined`, where the operation is.
#[cfg(feature = "coremath-c")]
pub fn correctly_rounded_defined(
    op: MathOperator,
    a: f64,
    b: f64,
    field: &'static str,
) -> Result<f64> {
    defined(op, a, b, correctly_rounded(op, a, b), field)
}

/// Inverts a linear spline whose calibrated values are strictly monotonic.
///
/// # Arguments
///
/// * `y`           - The calibrated value.
/// * `points`      - The spline's (raw, calibrated) points.
/// * `extrapolate` - Whether values outside the points extend the first
///                   or last segment.
/// * `field`       - The field's name, for errors.
///
/// # Returns
///
/// The raw value.
///
/// # Errors
///
/// `Calibration` if `y` is outside the points and `extrapolate` is
/// false.
///
/// # Panics
///
/// Can panic if `points` has fewer than two points, which XTCE does not
/// allow.
pub fn spline_inverse(
    y: f64,
    points: &[(f64, f64)],
    extrapolate: bool,
    field: &'static str,
) -> Result<f64> {
    spline_inverse_of(y, points, |&p| p, extrapolate, field)
}

/// Inverts a linear spline calibrator, as [`spline_inverse`] does, on
/// points of any type.
///
/// # Arguments
///
/// * `y`           - The calibrated value.
/// * `pts`         - The points.
/// * `point`       - Gives a point's raw and calibrated values.
/// * `extrapolate` - Whether values outside the points are allowed.
/// * `field`       - The field's name, for errors.
///
/// # Returns
///
/// The raw value.
///
/// # Errors
///
/// `Calibration` if `y` is outside the points and `extrapolate` is false.
pub fn spline_inverse_of<T>(
    y: f64,
    pts: &[T],
    point: impl Fn(&T) -> (f64, f64),
    extrapolate: bool,
    field: &'static str,
) -> Result<f64> {
    let p = |k: usize| point(&pts[k]);
    let n = pts.len();
    let flip = |(a, b): (f64, f64)| (b, a);
    for i in 0..n - 1 {
        let (a, b) = (p(i).1, p(i + 1).1);
        if (a <= y && y <= b) || (b <= y && y <= a) {
            return Ok(lerp(y, flip(p(i)), flip(p(i + 1))));
        }
    }
    if !extrapolate {
        return Err(PacketError::Calibration { field });
    }
    let increasing = p(n - 1).1 > p(0).1;
    let before = (y < p(0).1) == increasing;
    Ok(if before {
        lerp(y, flip(p(0)), flip(p(1)))
    } else {
        lerp(y, flip(p(n - 2)), flip(p(n - 1)))
    })
}

// --- sizes from other fields -------------------------------------------------

/// Computes a size or count that another field gives (an XTCE
/// `DynamicValue`): `(slope * x + intercept) / unit`.
///
/// # Arguments
///
/// * `x`         - The other field's value.
/// * `slope`     - The linear adjustment's slope.
/// * `intercept` - The linear adjustment's intercept.
/// * `unit`      - 8 for a size in bits used in whole bytes, otherwise 1.
/// * `max`       - The largest size or count allowed.
/// * `field`     - The sized field's name, for errors.
///
/// # Returns
///
/// The size or count.
///
/// # Errors
///
/// `BadSize` unless the result is a whole number from 0 to `max`.
pub fn dynamic_size(
    x: f64,
    slope: f64,
    intercept: f64,
    unit: u32,
    max: usize,
    field: &'static str,
) -> Result<usize> {
    let y = slope * x + intercept;
    let unit = unit as f64;
    if y.is_nan()
        || y < 0.0
        || math::fract(y) != 0.0
        || math::fract(y / unit) != 0.0
        || y / unit > max as f64
    {
        return Err(PacketError::BadSize { field });
    }
    Ok((y / unit) as usize)
}

/// Measures an entry of `count` pieces, for a location from an end.
///
/// # Arguments
///
/// * `count` - How many pieces it has.
/// * `each`  - The bits of each piece.
/// * `gap`   - The bits between each two pieces.
///
/// # Returns
///
/// Its bits: none for no pieces.
pub fn span_bits(count: usize, each: usize, gap: usize) -> usize {
    if count == 0 {
        0
    } else {
        count * each + (count - 1) * gap
    }
}

/// Element `i` of `v`, an array whose count another field gives.  Fails with
/// `BadSize`, naming `field`, if `v` has no element `i`.
pub fn element<'a, T>(
    v: &'a [T],
    i: usize,
    field: &'static str,
) -> Result<&'a T> {
    element_index(v.len(), i, field)?;
    Ok(&v[i])
}

/// Checks, when a command is encoded, that an array argument of `len`
/// elements, whose size is known only when the command is sent, holds the
/// element at place `i` that an ArgumentAssignment gives a value, under
/// `--resolve-open assignment-variable-element:refuse-if-short`
/// (undefined 175).
///
/// # Arguments
///
/// * `len`   - The array's length.
/// * `i`     - The element's place, counted from 0.
/// * `field` - The array's name, for errors.
///
/// # Errors
///
/// `ShortArray`, naming the array, the place and the length, if it
/// doesn't.
pub fn assigned_element(
    len: usize,
    i: usize,
    field: &'static str,
) -> Result<()> {
    if i < len {
        Ok(())
    } else {
        Err(PacketError::ShortArray {
            field,
            index: i,
            size: len,
        })
    }
}

/// Checks that an array of `len` elements, whose count another field
/// gives, has element `i`.
///
/// # Arguments
///
/// * `len`   - The array's length.
/// * `i`     - The element's index.
/// * `field` - The array's name, for errors.
///
/// # Errors
///
/// `BadSize` if it doesn't.
pub fn element_index(len: usize, i: usize, field: &'static str) -> Result<()> {
    if i < len {
        Ok(())
    } else {
        Err(PacketError::BadSize { field })
    }
}

/// Gives an element of a multi-dimensional array whose count varies in a
/// dimension after the first.
///
/// # Arguments
///
/// * `v`      - The array, flattened.
/// * `i`      - The element's index apart from the varying dimension.
/// * `stride` - What one step in the varying dimension adds to `i`, as
///              a multiple of that dimension's count.
/// * `per`    - The elements for each step of the varying dimension, so
///              that it has `d = v.len() / per` steps.
/// * `need`   - The least `d` the reference needs.
/// * `field`  - The array's name, for errors.
///
/// # Returns
///
/// Element `i + stride * d` of `v`.
///
/// # Errors
///
/// `BadSize` unless `d` is at least `need` and `v` has that element.
pub fn element_at<'a, T>(
    v: &'a [T],
    i: usize,
    stride: usize,
    per: usize,
    need: usize,
    field: &'static str,
) -> Result<&'a T> {
    element_count(v.len(), per, need, field)?;
    let d = v.len() / per;
    v.get(i + stride * d).ok_or(PacketError::BadSize { field })
}

/// Checks that a multi-dimensional array of `len` elements, whose count
/// another field gives, has at least `need` in each of its `per` parts.
///
/// # Arguments
///
/// * `len`   - The array's length.
/// * `per`   - How many parts it divides into.
/// * `need`  - The elements each part needs.
/// * `field` - The array's name, for errors.
///
/// # Errors
///
/// `BadSize` if it doesn't.
pub fn element_count(
    len: usize,
    per: usize,
    need: usize,
    field: &'static str,
) -> Result<()> {
    if len / per >= need {
        Ok(())
    } else {
        Err(PacketError::BadSize { field })
    }
}

/// Checks a RepeatEntry count, which XTCE says "must be positive".
///
/// # Arguments
///
/// * `n`     - The count.
/// * `field` - The repeated field's name, for errors.
///
/// # Returns
///
/// `n`.
///
/// # Errors
///
/// `BadSize` if `n` is 0.
pub fn positive(n: usize, field: &'static str) -> Result<usize> {
    if n == 0 {
        return Err(PacketError::BadSize { field });
    }
    Ok(n)
}

/// Computes the value of the field that gives a size or count (the
/// inverse of [`dynamic_size`] followed by multiplying by `factor`), for
/// encoding a field computed from the length of the value it sizes.
///
/// # Arguments
///
/// * `n`         - The size or count.
/// * `slope`     - The linear adjustment's slope.
/// * `intercept` - The linear adjustment's intercept.
/// * `unit`      - 8 for a size in bits used in whole bytes, otherwise 1.
/// * `factor`    - What the decoded size or count is multiplied by.
/// * `field`     - The sized value's name, for errors.
///
/// # Returns
///
/// The source field's value.
///
/// # Errors
///
/// `BadSize` when no whole number gives exactly `n`.
pub fn size_source(
    n: usize,
    slope: f64,
    intercept: f64,
    unit: u32,
    factor: usize,
    field: &'static str,
) -> Result<i64> {
    let bad = PacketError::BadSize { field };
    if !n.is_multiple_of(factor) {
        return Err(bad);
    }
    let y = ((n / factor) as f64) * unit as f64;
    let v = (y - intercept) / slope;
    if v.is_nan() || v.abs() >= 9.2e18 {
        return Err(bad);
    }
    let x = math::floor(v + 0.5);
    // Accept only a value that decoding maps back to exactly `n`.
    if slope * x + intercept != y {
        return Err(bad);
    }
    Ok(x as i64)
}

// --- strings -----------------------------------------------------------------

/// A character set of XTCE's `StringDataEncoding`.  XTCE's UTF-16 and
/// UTF-32 start with a byte order mark and are read in the byte order it
/// gives; they are written big endian, or little endian for the `BomLe`
/// ones (a `leastSignificantByteFirst` byte order).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Charset {
    /// UTF-8.
    Utf8,
    /// US-ASCII.
    Ascii,
    /// ISO-8859-1.
    Latin1,
    /// Windows-1252.
    Windows1252,
    /// UTF-16, with a byte order mark, written big endian.
    Utf16,
    /// UTF-16, with a byte order mark, written little endian.
    Utf16BomLe,
    /// UTF-16BE.
    Utf16Be,
    /// UTF-16LE.
    Utf16Le,
    /// UTF-32, with a byte order mark, written big endian.
    Utf32,
    /// UTF-32, with a byte order mark, written little endian.
    Utf32BomLe,
    /// UTF-16 as Java reads and writes it, for `--match-implementation
    /// utf-byte-order:yamcs`: written big endian after a byte order mark,
    /// read in the order a mark gives, or big endian without one.
    Utf16Java,
    /// UTF-32 as Java reads and writes it: written big endian with no
    /// byte order mark, read in the order a mark gives, or big endian
    /// without one.
    Utf32Java,
    /// UTF-32BE.
    Utf32Be,
    /// UTF-32LE.
    Utf32Le,
}

impl Charset {
    /// Looks up a string encoding by the name the runtimes give it: XTCE's,
    /// or for the byte order mark's variants `UTF-16/LE` and `UTF-32/LE`
    /// (little endian after the mark) and `UTF-16/J` and `UTF-32/J`
    /// (Java's, whose mark is optional).
    /// (Java's, whose mark is optional).
    ///
    /// # Arguments
    ///
    /// * `name` - The name, such as `UTF-8`.
    ///
    /// # Returns
    ///
    /// The encoding, or `None` for a name that is not one.
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "UTF-8" => Self::Utf8,
            "US-ASCII" => Self::Ascii,
            "ISO-8859-1" => Self::Latin1,
            "Windows-1252" => Self::Windows1252,
            "UTF-16" => Self::Utf16,
            "UTF-16/LE" => Self::Utf16BomLe,
            "UTF-16BE" => Self::Utf16Be,
            "UTF-16LE" => Self::Utf16Le,
            "UTF-32" => Self::Utf32,
            "UTF-32/LE" => Self::Utf32BomLe,
            "UTF-16/J" => Self::Utf16Java,
            "UTF-32/J" => Self::Utf32Java,
            "UTF-32BE" => Self::Utf32Be,
            "UTF-32LE" => Self::Utf32Le,
            _ => return None,
        })
    }

    /// Looks up a character set by the number the C interface gives it,
    /// `XTCE_PK_UTF8` and so on.
    ///
    /// # Arguments
    ///
    /// * `cs` - The number.
    ///
    /// # Returns
    ///
    /// The character set, or `None` for a number that is not one.
    pub fn from_code(cs: i32) -> Option<Self> {
        const SETS: [Option<Charset>; 14] = [
            Some(Charset::Utf8),
            Some(Charset::Ascii),
            Some(Charset::Latin1),
            Some(Charset::Windows1252),
            Some(Charset::Utf16),
            Some(Charset::Utf16Be),
            Some(Charset::Utf16Le),
            Some(Charset::Utf16BomLe),
            Some(Charset::Utf16Java),
            Some(Charset::Utf32),
            Some(Charset::Utf32Be),
            Some(Charset::Utf32Le),
            Some(Charset::Utf32BomLe),
            Some(Charset::Utf32Java),
        ];
        usize::try_from(cs)
            .ok()
            .and_then(|i| SETS.get(i).copied().flatten())
    }

    /// Gives the bytes in one code unit.
    ///
    /// # Returns
    ///
    /// 1, 2 or 4.
    pub fn unit(self) -> usize {
        match self {
            Charset::Utf16
            | Charset::Utf16BomLe
            | Charset::Utf16Java
            | Charset::Utf16Be
            | Charset::Utf16Le => 2,
            Charset::Utf32
            | Charset::Utf32BomLe
            | Charset::Utf32Java
            | Charset::Utf32Be
            | Charset::Utf32Le => 4,
            _ => 1,
        }
    }

    /// Tells whether text in the set must start with a byte order mark.
    ///
    /// # Returns
    ///
    /// Whether it must: XTCE's UTF-16 and UTF-32.
    pub fn has_bom(self) -> bool {
        matches!(
            self,
            Charset::Utf16
                | Charset::Utf16BomLe
                | Charset::Utf32
                | Charset::Utf32BomLe
        )
    }

    /// Tells whether text in the set may start with a byte order mark,
    /// which then gives its byte order, as Java's UTF-16 and UTF-32 may.
    ///
    /// # Returns
    ///
    /// Whether it may, though it need not.
    pub fn optional_bom(self) -> bool {
        matches!(self, Charset::Utf16Java | Charset::Utf32Java)
    }

    /// Tells whether text in the set is written with a byte order mark.
    ///
    /// # Returns
    ///
    /// Whether it is.
    pub fn writes_bom(self) -> bool {
        self.has_bom() || self == Charset::Utf16Java
    }

    /// Tells whether text in the set is written little endian.
    ///
    /// # Returns
    ///
    /// Whether it is.
    pub fn little(self) -> bool {
        matches!(
            self,
            Charset::Utf16Le
                | Charset::Utf16BomLe
                | Charset::Utf32Le
                | Charset::Utf32BomLe
        )
    }
}

/// Unicode code points of Windows-1252 bytes 0x80 to 0x9f; 0 for the five
/// bytes it leaves undefined.
pub(crate) const WINDOWS_1252: [u16; 32] = [
    0x20ac, 0, 0x201a, 0x0192, 0x201e, 0x2026, 0x2020, 0x2021, 0x02c6, 0x2030,
    0x0160, 0x2039, 0x0152, 0, 0x017d, 0, 0, 0x2018, 0x2019, 0x201c, 0x201d,
    0x2022, 0x2013, 0x2014, 0x02dc, 0x2122, 0x0161, 0x203a, 0x0153, 0, 0x017e,
    0x0178,
];

/// Layout of a string field.  At most one of `terminator` and
/// `size_tag_bits` is set; a fixed size with neither (`size_tag_bits` 0) is
/// the string's own: all of its bytes, zeros too.
#[derive(Debug, Clone, Copy)]
pub struct StringSpec<'a> {
    /// Bits the field always occupies, or `None` for variable-size strings.
    pub fixed_bits: Option<usize>,
    /// Upper bound on the bits the field occupies.
    pub max_bits: usize,
    /// The bytes that end the string, found only where a code unit starts.
    pub terminator: Option<&'a [u8]>,
    /// The bits of the size tag before the content, or 0 for none.
    pub size_tag_bits: u32,
    /// Whether a size tag of more than a byte, read least significant
    /// bit first, has its 8-bit groups combined least significant first
    /// (see [`BitReader::tag_ordered`]).
    pub tag_little: bool,
    /// The character set.
    pub charset: Charset,
    /// What the size tag counts (`--resolve-open size-tag-unit`).
    pub tag_unit: TagUnit,
    /// Whether a fixed size with neither a terminator nor a size tag must
    /// be filled: encoding refuses a shorter string with
    /// [`PacketError::OutOfRange`] rather than following it with zeros
    /// (`--resolve-open string-fixed-padding:keep-padding`).
    pub must_fill: bool,
    /// Whether the terminator of a fixed-size string, or of one whose
    /// size another value gives, always follows it, so that the string
    /// never fills the field: its size counts the characters alone, the
    /// terminator taking bits of its own (`--resolve-open
    /// string-size-includes:counted-apart`), or the size given must hold
    /// the terminator (`missing-terminator:runtime-error`). Decoding a
    /// field with no terminator fails with [`PacketError::Unterminated`],
    /// and encoding a string that leaves no room for one with
    /// [`PacketError::TooLong`].
    pub always_terminated: bool,
    /// Whether another value gives the field's size, as
    /// [`StringSpec::sized`] makes it: the bytes after its terminator are
    /// then space left within that size, bits no entry occupies, which
    /// decoding checks are zero when [`BitReader::set_check_unused`] asks
    /// (`--resolve-open unused-bits:must-be-zero`, undefined 6).  Those
    /// after a size tag's content are checked so for any fixed size.
    pub sized: bool,
}

impl<'a> StringSpec<'a> {
    /// Makes the spec of a string whose size another field gives.
    ///
    /// # Arguments
    ///
    /// * `bytes` - The bytes the string occupies.
    ///
    /// # Returns
    ///
    /// This spec, but occupying exactly `bytes` bytes, and marked as
    /// sized by another value ([`StringSpec::sized`]).
    pub fn sized(&self, bytes: usize) -> StringSpec<'a> {
        StringSpec {
            fixed_bits: Some(bytes * 8),
            max_bits: bytes * 8,
            sized: true,
            ..*self
        }
    }
}

/// The most bytes a terminator may have: reading a string that one ends
/// keeps no more than this, and a terminator past the last code unit, in
/// a window.  A longer one is refused with [`PacketError::BadSize`].
pub const MAX_TERMINATOR: usize = 16;

/// Whether `n` bytes after a `tag`-bit size tag fit in `bits` bits.  Avoids
/// `n * 8`, which can overflow `usize` for a size tag read from a packet.
fn fits(n: u64, tag: u32, bits: usize) -> bool {
    let tag = tag as usize;
    tag <= bits && n <= ((bits - tag) / 8) as u64
}

/// Finds a string's terminator where a code unit starts.
///
/// # Arguments
///
/// * `b`    - The string's bytes.
/// * `term` - The terminator's bytes.
/// * `unit` - The bytes in one code unit; 0 is taken as 1.
///
/// # Returns
///
/// The first position of `term` in `b` that starts a code unit, or `None`.
pub fn find_unit(b: &[u8], term: &[u8], unit: usize) -> Option<usize> {
    (0..=b.len().checked_sub(term.len())?)
        .step_by(unit.max(1))
        .find(|&i| &b[i..i + term.len()] == term)
}

#[cfg(feature = "alloc")]
/// Reads a string field.
///
/// # Arguments
///
/// * `r`     - The reader, at the field.
/// * `spec`  - The field's layout.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The string, without its terminator or size tag.
///
/// # Errors
///
/// `Truncated` if the packet ends first, `TooLong` if the string is
/// longer than its encoding allows, `InvalidString` if its bytes are
/// not valid in its character set or not valid UTF-8, `BadSize` for
/// a variable-size string's terminator longer than [`MAX_TERMINATOR`],
/// and `Unused` if bits left within its size after its content aren't
/// zero when [`BitReader::set_check_unused`] asks (see
/// [`StringSpec::sized`]).
pub fn read_string(
    r: &mut BitReader<'_>,
    spec: &StringSpec,
    field: &'static str,
) -> Result<String> {
    let mut wire = Vec::new();
    let mut out = String::new();
    read_string_into(r, spec, &mut wire, &mut out, field)?;
    Ok(out)
}

#[cfg(feature = "alloc")]
/// Reads a string field, as [`read_string`] does, into storage the
/// caller keeps, which it allocates nothing for when the storage has room
/// for the field: a program that reads many packets can then read
/// without allocating.
///
/// # Arguments
///
/// * `r`     - The reader, at the field.
/// * `spec`  - How the string is encoded.
/// * `wire`  - Storage for the field's bytes as they are on the wire; what
///             it held is replaced.
/// * `out`   - Where the text goes, as UTF-8; what it held is replaced, and it
///             is left empty if reading fails.
/// * `field` - The field's name, for errors.
///
/// # Errors
///
/// As [`read_string`]'s.
pub fn read_string_into(
    r: &mut BitReader<'_>,
    spec: &StringSpec,
    wire: &mut Vec<u8>,
    out: &mut String,
    field: &'static str,
) -> Result<()> {
    wire.clear();
    let mut b = core::mem::take(out).into_bytes();
    b.clear();
    let got = read_wire(r, spec, wire, field)
        .and_then(|()| decode_text(spec.charset, wire, &mut b, field));
    let bad = got.is_err() || core::str::from_utf8(&b).is_err();
    if bad {
        b.clear();
    }
    // The bytes are UTF-8 now, or none, so this keeps their storage.
    *out = String::from_utf8(b).unwrap_or_default();
    match got {
        Err(e) => Err(e),
        Ok(()) if bad => Err(PacketError::InvalidString { field }),
        Ok(()) => Ok(()),
    }
}

/// Reads a string field, as [`read_string`] does, into a string of at
/// most `N` bytes, from at most `W` bytes on the wire.
///
/// # Arguments
///
/// * `r`     - The reader, at the field.
/// * `spec`  - The field's layout.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The string, without its terminator or size tag.
///
/// # Errors
///
/// As [`read_string`], and `TooLong` if the string does not fit in `N`
/// bytes or `W` bytes on the wire.
pub fn read_fixed_string<const N: usize, const W: usize>(
    r: &mut BitReader<'_>,
    spec: &StringSpec,
    field: &'static str,
) -> Result<FixedString<N>> {
    let mut wire = FixedBytes::<W>::new();
    read_wire(r, spec, &mut wire, field)?;
    let mut b = FixedBytes::new();
    decode_text(spec.charset, &wire, &mut b, field)?;
    FixedString::from_utf8(b).map_err(|_| PacketError::InvalidString { field })
}

/// Reads a string field into a buffer, without allocating: the bytes in
/// its character set go at the end of `out` and are converted to UTF-8
/// in place, into its start.
///
/// # Arguments
///
/// * `r`     - The reader, at the field.
/// * `spec`  - The field's layout.
/// * `out`   - Filled in with the string as UTF-8; its size is the most
///             bytes it holds, which must be at least the most UTF-8
///             bytes the most bytes the field holds can give.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The string's length in bytes.
///
/// # Errors
///
/// As [`read_string`]'s, `TooLong` also if `out` can't hold the string.
pub fn read_string_to(
    r: &mut BitReader<'_>,
    spec: &StringSpec,
    out: &mut [u8],
    field: &'static str,
) -> Result<usize> {
    let cap = out.len();
    let wire = spec.fixed_bits.unwrap_or(spec.max_bits) / 8;
    let at = match spec.charset {
        Charset::Utf8 | Charset::Ascii => 0,
        _ => cap.saturating_sub(wire),
    };
    let mut n = 0;
    read_wire_to(r, spec, &mut out[at..], &mut n, field)?;
    let mut d = InPlace {
        buf: out,
        at,
        n,
        len: 0,
    };
    decode_into(spec.charset, &mut d, field)?;
    Ok(d.len)
}

/// Reads the bytes of a string's content, before its terminator, into a
/// buffer, as [`read_string_to`] does before it converts them.
///
/// # Arguments
///
/// * `r`     - The reader, at the field.
/// * `spec`  - The field's layout.
/// * `b`     - Filled in with the content's bytes; its size is the most
///             there may be.
/// * `n`     - Set to how many bytes of content there are, as far as it
///             got if reading fails.
/// * `field` - The field's name, for errors.
///
/// # Errors
///
/// `Truncated` if the packet ends first; `TooLong` if the size tag or
/// the bytes before the terminator pass the field's size or `b`'s
/// capacity; `Unterminated` if a field that
/// [`StringSpec::always_terminated`] says must hold a terminator holds
/// none; `BadSize` if the terminator of a variable-size string is
/// longer than [`MAX_TERMINATOR`]; and `Unused` as [`read_string`]'s.
pub fn read_wire_to(
    r: &mut BitReader<'_>,
    spec: &StringSpec,
    b: &mut [u8],
    n: &mut usize,
    field: &'static str,
) -> Result<()> {
    let mut sink = SliceSink { buf: b, len: 0 };
    let got = read_wire(r, spec, &mut sink, field);
    *n = sink.len;
    got
}

/// Reads the bytes of a string's content, before its terminator, and
/// moves past the whole field.  A terminator of a variable-size string
/// is looked for in a window of the last bytes read, which go to `b`
/// once it is clear that they don't start it, so `b` need only hold the
/// content.
///
/// # Arguments
///
/// * `r`     - The reader, at the field.
/// * `spec`  - The field's layout.
/// * `b`     - Where to append the content's bytes.
/// * `field` - The field's name, for errors.
///
/// # Errors
///
/// `Truncated` if the packet ends first; `TooLong` if the size tag or
/// the bytes before the terminator pass the field's size or `b`'s
/// capacity; `Unterminated` if a field that
/// [`StringSpec::always_terminated`] says must hold a terminator holds
/// none; `BadSize` if the terminator of a variable-size string is
/// longer than [`MAX_TERMINATOR`]; and `Unused` if bits left within
/// its size after its content aren't zero when
/// [`BitReader::set_check_unused`] asks.
fn read_wire<S: ByteSink>(
    r: &mut BitReader<'_>,
    spec: &StringSpec,
    b: &mut S,
    field: &'static str,
) -> Result<()> {
    let start = r.position();
    let unit = spec.charset.unit();
    let tag = spec.size_tag_bits;
    match (spec.fixed_bits, spec.terminator) {
        (Some(bits), Some(term)) => {
            r.bytes_into(bits / 8, b, field)?;
            match find_unit(b.bytes(), term, unit) {
                Some(i) => {
                    if spec.sized {
                        // The space left after the terminator, within the
                        // size another value gives (undefined 6).
                        let end = start + (i + term.len()) * 8;
                        r.unused(end, start + bits, field)?;
                    }
                    b.truncate(i)
                }
                None if spec.always_terminated => {
                    return Err(PacketError::Unterminated { field });
                }
                None => {}
            }
        }
        (Some(bits), None) if tag == 0 => {
            // Neither a terminator nor a size tag: the whole field.
            r.bytes_into(bits / 8, b, field)?;
        }
        (Some(bits), None) => {
            let n = r.tag_ordered(tag, spec.tag_little, field)?;
            read_tagged(r, spec, n, bits, b, field)?;
            r.seek(start, bits as i64, field)?;
        }
        (None, Some(term)) => read_terminated(r, spec, term, b, field)?,
        (None, None) => {
            let n = r.tag_ordered(tag, spec.tag_little, field)?;
            read_tagged(r, spec, n, spec.max_bits, b, field)?;
        }
    }
    Ok(())
}

/// Reads the content of a string that a size tag measures.
///
/// # Arguments
///
/// * `r`     - The reader, just past the tag.
/// * `spec`  - The field's layout.
/// * `n`     - The tag's value.
/// * `room`  - The bits the field may take, the tag's among them.
/// * `b`     - Where to append the content's bytes.
/// * `field` - The field's name, for errors.
///
/// # Errors
///
/// `TooLong` if the content would pass `room`; `InvalidValue` for a tag
/// counting bits that isn't whole bytes; `InvalidString` for a byte that
/// starts no UTF-8 character, or a missing byte order mark that the
/// character set requires, where the tag counts characters; and
/// `Truncated` if the packet ends first.
fn read_tagged<S: ByteSink>(
    r: &mut BitReader<'_>,
    spec: &StringSpec,
    n: u64,
    room: usize,
    b: &mut S,
    field: &'static str,
) -> Result<()> {
    let tag = spec.size_tag_bits;
    if spec.tag_unit != TagUnit::Characters {
        let n = tag_bytes(spec, n, field)?;
        if !fits(n, tag, room) {
            return Err(PacketError::TooLong { field });
        }
        return r.bytes_into(n as usize, b, field);
    }
    let cs = spec.charset;
    let unit = cs.unit();
    let start = b.bytes().len();
    let used = |b: &S| (b.bytes().len() - start) as u64;
    let mut le = cs.little();
    // A byte order mark, which no character of the text is, comes first;
    // where it may be left out, a unit that isn't one starts the first
    // character.
    let mut pending = false;
    if cs.has_bom() || (cs.optional_bom() && n > 0) {
        if !fits(unit as u64, tag, room) {
            return Err(PacketError::TooLong { field });
        }
        r.bytes_into(unit, b, field)?;
        let (mark, little) = bom(cs, &b.bytes()[start..], field)?;
        le = little;
        pending = mark == 0;
    }
    for _ in 0..n {
        if !pending {
            if !fits(used(b) + unit as u64, tag, room) {
                return Err(PacketError::TooLong { field });
            }
            r.bytes_into(unit, b, field)?;
        }
        pending = false;
        let at = b.bytes().len() - unit;
        let lead = &b.bytes()[at..];
        // The code units after the first that the character takes.
        let more = match (cs, unit) {
            (Charset::Utf8, _) => match lead[0] {
                0x00..=0x7f => 0,
                0xc2..=0xdf => 1,
                0xe0..=0xef => 2,
                0xf0..=0xf4 => 3,
                _ => return Err(PacketError::InvalidString { field }),
            },
            (_, 2) => {
                let pair = [lead[0], lead[1]];
                let u = if le {
                    u16::from_le_bytes(pair)
                } else {
                    u16::from_be_bytes(pair)
                };
                usize::from((0xd800..0xdc00).contains(&u))
            }
            _ => 0,
        };
        if more > 0 {
            if !fits(used(b) + (more * unit) as u64, tag, room) {
                return Err(PacketError::TooLong { field });
            }
            r.bytes_into(more * unit, b, field)?;
        }
    }
    Ok(())
}

/// What a string's size tag counts (`--resolve-open size-tag-unit`,
/// undefined 12). The numbers are the C interface's `XTCE_PK_TAG_BYTES`
/// and the rest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum TagUnit {
    /// The string's bytes (`bytes`), a byte order mark among them.
    #[default]
    Bytes = 0,
    /// The string's bits (`bits`), a byte order mark among them; a tag
    /// that isn't whole bytes is refused with
    /// [`PacketError::InvalidValue`].
    Bits = 1,
    /// The string's characters (`characters`), a byte order mark not
    /// among them, as it is no character of the text.
    Characters = 2,
}

impl TagUnit {
    /// Gives the unit a number names.
    ///
    /// # Arguments
    ///
    /// * `code` - The number, 0, 1 or 2.
    ///
    /// # Returns
    ///
    /// The unit, or `None` for any other number.
    pub fn from_code(code: i32) -> Option<Self> {
        match code {
            0 => Some(Self::Bytes),
            1 => Some(Self::Bits),
            2 => Some(Self::Characters),
            _ => None,
        }
    }
}

/// Gives the bytes a string's size tag counts, where it counts bytes or
/// bits.
///
/// # Arguments
///
/// * `spec`  - The string's layout.
/// * `n`     - The tag's value.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The bytes: `n`, or `n` / 8 where the tag counts bits.
///
/// # Errors
///
/// `InvalidValue` where the tag counts bits and `n` isn't whole bytes.
fn tag_bytes(spec: &StringSpec, n: u64, field: &'static str) -> Result<u64> {
    if spec.tag_unit != TagUnit::Bits {
        return Ok(n);
    }
    if !n.is_multiple_of(8) {
        return Err(PacketError::InvalidValue { field });
    }
    Ok(n / 8)
}

/// Reads the content of a variable-size string that a terminator ends, a
/// code unit at a time.  The last bytes read wait in a window until it is
/// clear that they don't start the terminator.
///
/// # Arguments
///
/// * `r`     - The reader, at the field.
/// * `spec`  - The field's layout.
/// * `term`  - Its terminator.
/// * `b`     - Where to append the content's bytes.
/// * `field` - The field's name, for errors.
///
/// # Errors
///
/// As [`read_wire`]'s.
fn read_terminated<S: ByteSink>(
    r: &mut BitReader<'_>,
    spec: &StringSpec,
    term: &[u8],
    b: &mut S,
    field: &'static str,
) -> Result<()> {
    let unit = spec.charset.unit();
    let t = term.len();
    if t > MAX_TERMINATOR {
        return Err(PacketError::BadSize { field });
    }
    let mut win = [0u8; MAX_TERMINATOR + 4];
    let (mut total, mut wn) = (0usize, 0usize);
    loop {
        if (total + unit) * 8 > spec.max_bits {
            return Err(PacketError::TooLong { field });
        }
        r.bytes_to(&mut win[wn..wn + unit], field)?;
        wn += unit;
        total += unit;
        if wn >= t
            && (total - t).is_multiple_of(unit)
            && &win[wn - t..wn] == term
        {
            return b.append(&win[..wn - t], field);
        }
        // What can no longer start the terminator is content.
        if wn > t {
            let k = wn - t;
            b.append(&win[..k], field)?;
            win.copy_within(k..wn, 0);
            wn = t;
        }
    }
}

/// The input and output of a conversion to UTF-8.
trait Decoded {
    /// Gives the bytes to convert.
    ///
    /// # Returns
    ///
    /// The bytes.
    fn input(&self) -> &[u8];

    /// Appends a character's UTF-8.
    ///
    /// # Arguments
    ///
    /// * `c`     - The character.
    /// * `next`  - Where the input after the character starts.
    /// * `field` - The field's name, for errors.
    ///
    /// # Errors
    ///
    /// `TooLong` if the output can't hold it.
    fn push(&mut self, c: char, next: usize, field: &'static str)
        -> Result<()>;

    /// Appends the whole input, which is UTF-8 already.
    ///
    /// # Arguments
    ///
    /// * `field` - The field's name, for errors.
    ///
    /// # Errors
    ///
    /// `TooLong` if the output can't hold it.
    fn push_all(&mut self, field: &'static str) -> Result<()>;
}

/// A conversion whose input and output are apart.
struct Apart<'b, S> {
    /// The bytes to convert.
    b: &'b [u8],
    /// Where the UTF-8 goes.
    out: &'b mut S,
}

impl<S: ByteSink> Decoded for Apart<'_, S> {
    fn input(&self) -> &[u8] {
        self.b
    }

    fn push(&mut self, c: char, _: usize, field: &'static str) -> Result<()> {
        let mut buf = [0u8; 4];
        self.out.append(c.encode_utf8(&mut buf).as_bytes(), field)
    }

    fn push_all(&mut self, field: &'static str) -> Result<()> {
        self.out.append(self.b, field)
    }
}

/// A conversion in one buffer: the input lies at or after where its own
/// output goes, and the output replaces it from the buffer's start.
struct InPlace<'b> {
    /// The buffer.
    buf: &'b mut [u8],
    /// Where the input starts.
    at: usize,
    /// How many bytes of input there are.
    n: usize,
    /// How many bytes of output there are so far.
    len: usize,
}

impl Decoded for InPlace<'_> {
    fn input(&self) -> &[u8] {
        &self.buf[self.at..self.at + self.n]
    }

    fn push(
        &mut self,
        c: char,
        next: usize,
        field: &'static str,
    ) -> Result<()> {
        let end = self.len + c.len_utf8();
        // The output may not reach input still to be read.
        let limit = if next < self.n {
            self.at + next
        } else {
            self.buf.len()
        };
        if end > limit {
            return Err(PacketError::TooLong { field });
        }
        c.encode_utf8(&mut self.buf[self.len..end]);
        self.len = end;
        Ok(())
    }

    fn push_all(&mut self, _: &'static str) -> Result<()> {
        self.buf.copy_within(self.at..self.at + self.n, 0);
        self.len = self.n;
        Ok(())
    }
}

/// Finds a byte order mark at the start of a string, where its character
/// set has or may have one.
///
/// # Arguments
///
/// * `cs`    - The character set.
/// * `b`     - The string's bytes.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// How many bytes the mark has (0 for none), and whether the string is
/// little endian.
///
/// # Errors
///
/// `InvalidString` if `cs` requires a mark and there is none.
fn bom(cs: Charset, b: &[u8], field: &'static str) -> Result<(usize, bool)> {
    if !cs.has_bom() && !cs.optional_bom() {
        return Ok((0, cs.little()));
    }
    let (be, le): (&[u8], &[u8]) = if cs.unit() == 2 {
        (&[0xfe, 0xff], &[0xff, 0xfe])
    } else {
        (&[0, 0, 0xfe, 0xff], &[0xff, 0xfe, 0, 0])
    };
    if b.starts_with(be) {
        Ok((be.len(), false))
    } else if b.starts_with(le) {
        Ok((le.len(), true))
    } else if cs.has_bom() {
        Err(PacketError::InvalidString { field })
    } else {
        Ok((0, cs.little()))
    }
}

/// Decodes the character at a position of a string in a character set
/// other than UTF-8 and US-ASCII.
///
/// # Arguments
///
/// * `cs`    - The character set.
/// * `b`     - The string's bytes, a whole number of code units from `i`.
/// * `i`     - The character's position, moved past it.
/// * `le`    - Whether the string is little endian.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The character.
///
/// # Errors
///
/// `InvalidString` if the bytes there are not a character in `cs`.
fn next_char(
    cs: Charset,
    b: &[u8],
    i: &mut usize,
    le: bool,
    field: &'static str,
) -> Result<char> {
    let bad = PacketError::InvalidString { field };
    let unit = cs.unit();
    // A code unit at `at`, in the string's byte order.
    let word = |at: usize| {
        b[at..at + unit]
            .iter()
            .enumerate()
            .fold(0u32, |w, (j, &x)| {
                if le {
                    w | u32::from(x) << (8 * j)
                } else {
                    w << 8 | u32::from(x)
                }
            })
    };
    let mut c = word(*i);
    *i += unit;
    match unit {
        1 if cs == Charset::Windows1252 && (0x80..0xa0).contains(&c) => {
            // 0 marks the bytes it leaves undefined.
            c = u32::from(WINDOWS_1252[c as usize - 0x80]);
            if c == 0 {
                return Err(bad);
            }
        }
        2 if (0xd800..0xdc00).contains(&c) && *i + 2 <= b.len() => {
            let d = word(*i);
            if (0xdc00..0xe000).contains(&d) {
                c = 0x10000 + ((c - 0xd800) << 10) + (d - 0xdc00);
                *i += 2;
            }
        }
        _ => {}
    }
    char::from_u32(c).ok_or(bad)
}

/// Converts a string in a character set to UTF-8.  XTCE's UTF-16 and
/// UTF-32 must start with a byte order mark, which gives the byte order
/// of the rest; Java's may.
///
/// # Arguments
///
/// * `cs`    - The character set.
/// * `d`     - The string's bytes, and where the UTF-8 goes.
/// * `field` - The field's name, for errors.
///
/// # Errors
///
/// `InvalidString` if the bytes are not valid in `cs`, or a UTF-16 or
/// UTF-32 string has no byte order mark, and `TooLong` if the output
/// can't hold the UTF-8.
fn decode_into<D: Decoded>(
    cs: Charset,
    d: &mut D,
    field: &'static str,
) -> Result<()> {
    let bad = PacketError::InvalidString { field };
    let ok = match cs {
        Charset::Utf8 => Some(core::str::from_utf8(d.input()).is_ok()),
        Charset::Ascii => Some(d.input().is_ascii()),
        _ => None,
    };
    match ok {
        Some(true) => return d.push_all(field),
        Some(false) => return Err(bad),
        None => {}
    }
    let n = d.input().len();
    let (mut i, le) = bom(cs, d.input(), field)?;
    if !(n - i).is_multiple_of(cs.unit()) {
        return Err(bad);
    }
    while i < n {
        let c = next_char(cs, d.input(), &mut i, le, field)?;
        d.push(c, i, field)?;
    }
    Ok(())
}

/// Converts a string's bytes in its character set to UTF-8.
///
/// # Arguments
///
/// * `cs`    - The character set.
/// * `b`     - The string's bytes in `cs`.
/// * `out`   - Where to append the UTF-8.
/// * `field` - The field's name, for errors.
///
/// # Errors
///
/// As [`decode_into`]'s.
fn decode_text<S: ByteSink>(
    cs: Charset,
    b: &[u8],
    out: &mut S,
    field: &'static str,
) -> Result<()> {
    decode_into(cs, &mut Apart { b, out }, field)
}

/// Converts a string's bytes in its character set to UTF-8 in a buffer,
/// without allocating.
///
/// # Arguments
///
/// * `cs`    - The character set.
/// * `b`     - The string's bytes in `cs`.
/// * `out`   - Filled in with the UTF-8; its size is the most it holds.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The UTF-8's length in bytes.
///
/// # Errors
///
/// `InvalidString` if the bytes are not valid in `cs`, or a UTF-16 or
/// UTF-32 string has no byte order mark, and `TooLong` if `out` can't
/// hold the UTF-8.
pub fn decode_to(
    cs: Charset,
    b: &[u8],
    out: &mut [u8],
    field: &'static str,
) -> Result<usize> {
    let mut sink = SliceSink { buf: out, len: 0 };
    decode_text(cs, b, &mut sink, field)?;
    Ok(sink.len)
}

/// Finds a character's byte in an 8-bit character set.
///
/// # Arguments
///
/// * `cs` - The character set: ASCII, Latin-1 or Windows-1252.
/// * `c`  - The character.
///
/// # Returns
///
/// The byte, or `None` if `cs` has no byte for `c` or is not one of
/// those character sets.
pub fn byte_of(cs: Charset, c: char) -> Option<u8> {
    let u = c as u32;
    match cs {
        Charset::Ascii if u < 0x80 => Some(u as u8),
        Charset::Latin1 if u < 0x100 => Some(u as u8),
        Charset::Windows1252 if u < 0x80 || (0xa0..0x100).contains(&u) => {
            Some(u as u8)
        }
        Charset::Windows1252 => WINDOWS_1252
            .iter()
            .position(|&w| w != 0 && w as u32 == u)
            .map(|i| 0x80 + i as u8),
        _ => None,
    }
}

/// Encodes a character in a character set.
///
/// # Arguments
///
/// * `cs` - The character set.
/// * `c`  - The character.
///
/// # Returns
///
/// Its bytes, and how many there are, or `None` if `cs` can't hold it.
pub fn char_bytes(cs: Charset, c: char) -> Option<([u8; 4], usize)> {
    let mut out = [0u8; 4];
    let n = match cs.unit() {
        _ if cs == Charset::Utf8 => c.encode_utf8(&mut out).len(),
        1 => {
            out[0] = byte_of(cs, c)?;
            1
        }
        2 => {
            let mut u = [0u16; 2];
            let units = c.encode_utf16(&mut u);
            for (k, &x) in units.iter().enumerate() {
                let b = if cs.little() {
                    x.to_le_bytes()
                } else {
                    x.to_be_bytes()
                };
                out[2 * k..2 * k + 2].copy_from_slice(&b);
            }
            2 * units.len()
        }
        _ => {
            out = if cs.little() {
                (c as u32).to_le_bytes()
            } else {
                (c as u32).to_be_bytes()
            };
            4
        }
    };
    Some((out, n))
}

/// Encodes a string in a character set, giving each byte to `put`, and
/// measures the bytes and looks for a terminator in them in the same
/// pass.  XTCE's UTF-16 and UTF-32, and Java's UTF-16, start with a byte
/// order mark.
///
/// # Arguments
///
/// * `cs`    - The character set.
/// * `s`     - The string.
/// * `term`  - The string's terminator, or `None`.
/// * `put`   - Given each byte, in order.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// How many bytes there are, and whether `term` occurs in them where a
/// code unit starts.
///
/// # Errors
///
/// `InvalidString` if `cs` can't hold a character of `s`, `BadSize` if
/// `term` is longer than [`MAX_TERMINATOR`], and what `put` gives.
pub fn wire_bytes(
    cs: Charset,
    s: &str,
    term: Option<&[u8]>,
    mut put: impl FnMut(u8) -> Result<()>,
    field: &'static str,
) -> Result<(usize, bool)> {
    if term.is_some_and(|t| t.len() > MAX_TERMINATOR) {
        return Err(PacketError::BadSize { field });
    }
    let unit = cs.unit();
    let mut window = [0u8; MAX_TERMINATOR];
    let (mut len, mut found) = (0usize, false);
    let bom = cs.writes_bom().then_some('\u{feff}');
    for c in bom.into_iter().chain(s.chars()) {
        let (bytes, n) =
            char_bytes(cs, c).ok_or(PacketError::InvalidString { field })?;
        for &x in &bytes[..n] {
            window.copy_within(1.., 0);
            window[MAX_TERMINATOR - 1] = x;
            len += 1;
            if let Some(t) = term {
                let k = t.len();
                if len >= k
                    && (len - k) % unit == 0
                    && &window[MAX_TERMINATOR - k..] == t
                {
                    found = true;
                }
            }
            put(x)?;
        }
    }
    Ok((len, found))
}

/// Writes a string field, with its terminator or size tag, padding a
/// fixed-size field with zeros.
///
/// # Arguments
///
/// * `w`     - The writer, at the field.
/// * `spec`  - The field's layout.
/// * `s`     - The string.
/// * `field` - The field's name, for errors.
///
/// # Errors
///
/// `InvalidString` if the character set can't hold a character of `s`
/// or `s` contains the terminator; `OutOfRange` if it doesn't fill a
/// field that [`StringSpec::must_fill`] says it must; `TooLong` if it
/// does not fit in the field or its size tag (a shorter string in a
/// fixed field it needn't fill is followed by zeros); `BadSize` for a
/// terminator longer than
/// [`MAX_TERMINATOR`]; and `NoSpace` if the writer's buffer can't hold
/// it.
pub fn write_string<S: Sink>(
    w: &mut Writer<S>,
    spec: &StringSpec,
    s: &str,
    field: &'static str,
) -> Result<()> {
    let cs = spec.charset;
    let (len, has_term) =
        wire_bytes(cs, s, spec.terminator, |_| Ok(()), field)?;
    let tag = spec.size_tag_bits as usize;
    let too_long = PacketError::TooLong { field };
    match (spec.fixed_bits, spec.terminator) {
        (Some(bits), None) if tag == 0 => {
            // Neither a terminator nor a size tag: the string is the
            // whole field.
            let room = bits / 8;
            if len > room {
                return Err(too_long);
            }
            if spec.must_fill && len < room {
                return Err(PacketError::OutOfRange { field });
            }
            write_wire(w, cs, s, field)?;
            w.zeros((room - len) * 8)?;
        }
        (fixed, Some(term)) => {
            if has_term {
                return Err(PacketError::InvalidString { field });
            }
            let room = fixed.unwrap_or(spec.max_bits) / 8;
            // A fixed-size string may fill its field; otherwise the
            // terminator follows it.
            let need =
                if fixed.is_some() && len == room && !spec.always_terminated {
                    room
                } else {
                    len + term.len()
                };
            if need > room {
                return Err(too_long);
            }
            write_wire(w, cs, s, field)?;
            if len < room {
                w.bytes(term)?;
            }
            if fixed.is_some() {
                w.zeros((room - need) * 8)?;
            }
        }
        (fixed, None) => {
            let room = fixed.unwrap_or(spec.max_bits);
            let bits = len.checked_mul(8).and_then(|b| b.checked_add(tag));
            let count = match spec.tag_unit {
                TagUnit::Bytes => Some(len as u64),
                TagUnit::Bits => (len as u64).checked_mul(8),
                // A byte order mark is no character of the text.
                TagUnit::Characters => Some(s.chars().count() as u64),
            };
            let Some(count) = count.filter(|c| *c <= mask(spec.size_tag_bits))
            else {
                return Err(too_long);
            };
            if bits.is_none_or(|b| b > room) {
                return Err(too_long);
            }
            w.tag_ordered(spec.size_tag_bits, spec.tag_little, count)?;
            write_wire(w, cs, s, field)?;
            if let Some(bits) = fixed {
                w.zeros(bits - tag - len * 8)?;
            }
        }
    }
    Ok(())
}

/// Writes a string's bytes in a character set.
///
/// # Arguments
///
/// * `w`     - The writer.
/// * `cs`    - The character set, which can hold every character of `s`.
/// * `s`     - The string.
/// * `field` - The field's name, for errors.
///
/// # Errors
///
/// `NoSpace` if the writer's buffer can't hold them.
fn write_wire<S: Sink>(
    w: &mut Writer<S>,
    cs: Charset,
    s: &str,
    field: &'static str,
) -> Result<()> {
    if cs == Charset::Utf8 {
        return w.bytes(s.as_bytes());
    }
    wire_bytes(cs, s, None, |b| w.tag(8, u64::from(b)), field).map(|_| ())
}

#[cfg(feature = "alloc")]
/// Decodes a string's bytes in an XTCE string encoding, as
/// [`read_string`] does once it has them.
///
/// # Arguments
///
/// * `cs`    - The encoding.
/// * `b`     - The bytes: after a byte order mark, if the encoding has
///             one.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The string.
///
/// # Errors
///
/// `InvalidString` if the bytes aren't valid in the encoding, or lack a
/// byte order mark it requires.
pub fn decode_string(
    cs: Charset,
    b: &[u8],
    field: &'static str,
) -> Result<String> {
    let mut out = Vec::new();
    decode_text(cs, b, &mut out, field)?;
    String::from_utf8(out).map_err(|_| PacketError::InvalidString { field })
}

#[cfg(feature = "alloc")]
/// Encodes a string in an XTCE string encoding, as [`write_string`]
/// writes it, a byte order mark first where the encoding writes one.
///
/// # Arguments
///
/// * `cs`    - The encoding.
/// * `s`     - The string.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The bytes.
///
/// # Errors
///
/// `InvalidString` if the encoding can't hold a character of `s`.
pub fn encode_string(
    cs: Charset,
    s: &str,
    field: &'static str,
) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    wire_bytes(
        cs,
        s,
        None,
        |b| {
            out.push(b);
            Ok(())
        },
        field,
    )?;
    Ok(out)
}

/// Decodes a boolean encoded as one of two strings.
///
/// # Arguments
///
/// * `s`     - The string read.
/// * `one`   - The string for true.
/// * `zero`  - The string for false.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The boolean.
///
/// # Errors
///
/// `OutOfRange` for any other string.
pub fn bool_from_string(
    s: &str,
    one: &str,
    zero: &str,
    field: &'static str,
) -> Result<bool> {
    if s == one {
        Ok(true)
    } else if s == zero {
        Ok(false)
    } else {
        Err(PacketError::OutOfRange { field })
    }
}

#[cfg(feature = "alloc")]
/// The string a string field encoded as binary holds: all of its bytes,
/// which must be UTF-8.
pub fn string_from_bytes(b: Vec<u8>, field: &'static str) -> Result<String> {
    String::from_utf8(b).map_err(|_| PacketError::InvalidString { field })
}

/// [`string_from_bytes`] for a string of at most `N` bytes.
pub fn fixed_string_from_bytes<const N: usize>(
    b: FixedBytes<N>,
    field: &'static str,
) -> Result<FixedString<N>> {
    FixedString::from_utf8(b).map_err(|_| PacketError::InvalidString { field })
}

/// Writes a fixed-size binary field of whole bytes.
///
/// # Arguments
///
/// * `w`     - The writer, at the field.
/// * `b`     - The field's value.
/// * `n`     - The field's size in bytes.
/// * `field` - The field's name, for errors.
///
/// # Errors
///
/// `TooLong` if `b` is longer than `n` bytes, and `OutOfRange` if it is
/// shorter.
pub fn write_binary<S: Sink>(
    w: &mut Writer<S>,
    b: &[u8],
    n: usize,
    field: &'static str,
) -> Result<()> {
    write_binary_bits(w, b, n.saturating_mul(8), field)
}

/// Writes binary data that takes the rest of the packet (the Yamcs
/// reading of a SizeInBits of -1): all of it, which ends the packet.
///
/// # Arguments
///
/// * `w`     - The writer, at the field.
/// * `b`     - The field's value.
/// * `max`   - The most bytes the field may take.
/// * `field` - The field's name, for errors.
///
/// # Errors
///
/// `TooLong` if `b` is more than `max` bytes.
pub fn write_rest<S: Sink>(
    w: &mut Writer<S>,
    b: &[u8],
    max: usize,
    field: &'static str,
) -> Result<()> {
    if b.len() > max {
        return Err(PacketError::TooLong { field });
    }
    w.bytes(b)
}

/// Writes a fixed-size binary field of any number of bits, held
/// right-aligned as [`BitReader::binary`] reads it: the bits above the
/// field's in its first byte must be zero.
///
/// # Arguments
///
/// * `w`     - The writer, at the field.
/// * `b`     - The field's value, in `bits.div_ceil(8)` bytes.
/// * `bits`  - The field's size in bits.
/// * `field` - The field's name, for errors.
///
/// # Errors
///
/// `TooLong` if `b` is longer than the field's bytes, and `OutOfRange` if
/// it is shorter or its first byte has a bit set above the field's bits.
pub fn write_binary_bits<S: Sink>(
    w: &mut Writer<S>,
    b: &[u8],
    bits: usize,
    field: &'static str,
) -> Result<()> {
    let n = bits.div_ceil(8);
    if b.len() != n {
        return Err(if b.len() > n {
            PacketError::TooLong { field }
        } else {
            PacketError::OutOfRange { field }
        });
    }
    let lead = bits % 8;
    if lead == 0 {
        return w.bytes(b);
    }
    if b[0] >> lead != 0 {
        return Err(PacketError::OutOfRange { field });
    }
    w.tag(lead as u32, u64::from(b[0]))?;
    w.bytes(&b[1..])
}

// --- canonical text ----------------------------------------------------------
//
// `describe` output is identical in every language so that the runtimes can be
// compared byte for byte.

/// XTCE's concern levels, least to most.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum AlarmLevel {
    Normal,
    Watch,
    Warning,
    Distress,
    Critical,
    Severe,
}

impl AlarmLevel {
    /// Gives the level with an index.
    ///
    /// # Arguments
    ///
    /// * `i` - The index, 0 for `Normal`; 5 and above are `Severe`.
    ///
    /// # Returns
    ///
    /// The level.
    pub fn from_index(i: u8) -> Self {
        match i {
            0 => Self::Normal,
            1 => Self::Watch,
            2 => Self::Warning,
            3 => Self::Distress,
            4 => Self::Critical,
            _ => Self::Severe,
        }
    }

    /// Gives XTCE's name for the level.
    ///
    /// # Returns
    ///
    /// The name, in lower case, such as `"warning"`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Watch => "watch",
            Self::Warning => "warning",
            Self::Distress => "distress",
            Self::Critical => "critical",
            Self::Severe => "severe",
        }
    }
}

impl fmt::Display for AlarmLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// The most indices an alarm's entry has, one for each dimension of the
/// arrays its value is in: `XTCE_PK_MAX_RANK`.
pub const MAX_RANK: usize = 8;

/// The alarm of a value with one: a field, or a member or element inside
/// one. Its name is `pattern` with each `[]` holding the next of its
/// indices, which [`Alarm::name`] writes only when it is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Alarm {
    /// The value's name, with `[]` where each index goes, such as
    /// `grid[][]` or `recs[].temp`.
    pub pattern: &'static str,
    /// Its indices, as XTCE numbers them (each dimension from its
    /// StartingIndex), the first `rank` of them used.
    pub index: [u32; MAX_RANK],
    /// How many indices it has.
    pub rank: u8,
    /// Its level, or `None` when the value is absent or its parameter's
    /// ValidityCondition doesn't hold.
    pub level: Option<AlarmLevel>,
}

impl Alarm {
    /// Gives the indices the alarm's value has.
    ///
    /// # Returns
    ///
    /// The first `rank` of `index`.
    pub fn indices(&self) -> &[u32] {
        &self.index[..(self.rank as usize).min(MAX_RANK)]
    }

    /// Gives the alarm's name, which formatting writes: its pattern with
    /// its indices in place.
    ///
    /// # Returns
    ///
    /// The name, such as `grid[2][5]`.
    pub fn name(&self) -> AlarmName<'_> {
        AlarmName {
            pattern: self.pattern,
            index: self.indices(),
        }
    }
}

/// The name of an alarm's value, a pattern and its indices, which
/// formatting writes with each `[]` of the pattern holding the next
/// index: no text is made until it is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AlarmName<'a> {
    /// The name with `[]` where each index goes.
    pub pattern: &'a str,
    /// The indices.
    pub index: &'a [u32],
}

impl fmt::Display for AlarmName<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_alarm_name(f, self.pattern, self.index)
    }
}

/// Writes an alarm's name: its pattern with each `[]` holding the next of
/// its indices; a `[]` past the last index stays as it is.
///
/// # Arguments
///
/// * `f`       - Where the name is written.
/// * `pattern` - The name with `[]` where each index goes.
/// * `index`   - The indices.
///
/// # Returns
///
/// `Ok(())` once it is written.
///
/// # Errors
///
/// Fails if `f` does.
pub fn write_alarm_name<W: fmt::Write + ?Sized>(
    f: &mut W,
    pattern: &str,
    index: &[u32],
) -> fmt::Result {
    let mut rest = pattern;
    let mut next = index.iter();
    while let Some(at) = rest.find("[]") {
        f.write_str(&rest[..at])?;
        match next.next() {
            Some(i) => write!(f, "[{i}]")?,
            None => f.write_str("[]")?,
        }
        rest = &rest[at + 2..];
    }
    f.write_str(rest)
}

/// Gives the indices of an element of an array, as XTCE numbers them:
/// each dimension's from its StartingIndex, the last dimension's
/// changing fastest, as XTCE flattens arrays.
///
/// # Arguments
///
/// * `i`      - The element's place among the array's elements.
/// * `len`    - How many elements the array holds.
/// * `sizes`  - Each dimension's size, 0 for the one whose size varies,
///              which `len` gives.
/// * `starts` - Each dimension's StartingIndex.
/// * `out`    - Gets the indices, one for each dimension.
pub fn alarm_index(
    i: usize,
    len: usize,
    sizes: &[u32],
    starts: &[u32],
    out: &mut [u32],
) {
    let fixed: usize = sizes
        .iter()
        .filter(|&&n| n != 0)
        .map(|&n| n as usize)
        .product();
    let varying = len.checked_div(fixed).unwrap_or(0).max(1);
    let mut rest = i;
    for k in (0..sizes.len().min(out.len())).rev() {
        let n = match sizes[k] {
            0 => varying,
            n => n as usize,
        };
        let start = starts.get(k).copied().unwrap_or(0);
        out[k] = start.wrapping_add((rest % n) as u32);
        rest /= n;
    }
}

/// Checks, when the code is compiled, that a list with room for `N`
/// items holds the `M` a packet can give: `let () =
/// Room::<N, M>::CHECK;` fails to compile when `N` is less.
pub struct Room<const N: usize, const M: usize>;

impl<const N: usize, const M: usize> Room<N, M> {
    /// Fails to compile when `N` is less than `M`.
    pub const CHECK: () = assert!(N >= M, "the list has too little room");
}

/// A list of at most `N` items held in place, made once at setup, as
/// [`Alarms`], [`Validities`] and [`Outputs`] hold theirs.
#[derive(Debug, Clone, Copy)]
struct Bounded<T: Copy, const N: usize> {
    /// The items, the first `len` of them given.
    items: [T; N],
    /// How many there are.
    len: usize,
}

impl<T: Copy, const N: usize> Bounded<T, N> {
    /// Creates an empty list.
    ///
    /// # Arguments
    ///
    /// * `blank` - What fills the room not yet used.
    ///
    /// # Returns
    ///
    /// The list, with room for `N` items.
    const fn new(blank: T) -> Self {
        Self {
            items: [blank; N],
            len: 0,
        }
    }

    /// Empties the list.
    fn clear(&mut self) {
        self.len = 0;
    }

    /// Gives the room for the next item, if there is any.
    ///
    /// # Returns
    ///
    /// The item's place, now counted in the list, or `None` when the list
    /// holds `N`.
    fn next(&mut self) -> Option<&mut T> {
        let item = self.items.get_mut(self.len)?;
        self.len += 1;
        Some(item)
    }

    /// Adds an item.
    ///
    /// # Arguments
    ///
    /// * `item` - The item.
    ///
    /// # Panics
    ///
    /// If the list already holds `N`.
    fn push(&mut self, item: T) {
        *self.next().expect("room in the list") = item;
    }

    /// Gives the items.
    ///
    /// # Returns
    ///
    /// Those added since the list was made or last emptied.
    fn as_slice(&self) -> &[T] {
        &self.items[..self.len]
    }
}

/// Writes a list's items separated by `, `, as every runtime writes its
/// alarms, validity and outputs.
///
/// # Arguments
///
/// * `items` - The items.
/// * `f`     - Where they are written.
/// * `each`  - Writes one item.
///
/// # Returns
///
/// `Ok(())` once they are written.
///
/// # Errors
///
/// Fails if `f` or `each` does.
pub fn write_joined<W: fmt::Write + ?Sized, T>(
    items: impl IntoIterator<Item = T>,
    f: &mut W,
    mut each: impl FnMut(&mut W, T) -> fmt::Result,
) -> fmt::Result {
    for (i, item) in items.into_iter().enumerate() {
        if i > 0 {
            f.write_str(", ")?;
        }
        each(f, item)?;
    }
    Ok(())
}

/// The alarms of a packet's values with alarms, at most `N` of them: one
/// for each such value in no array, and one for each element decoded of
/// an array. The caller owns it, so that it is made once, at setup.
#[derive(Debug, Clone, Copy)]
pub struct Alarms<const N: usize> {
    /// The alarms.
    list: Bounded<Alarm, N>,
}

impl<const N: usize> Default for Alarms<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> Alarms<N> {
    /// Creates an empty list of alarms.
    ///
    /// # Returns
    ///
    /// The list, with room for `N` alarms.
    pub fn new() -> Self {
        Self {
            list: Bounded::new(Alarm {
                pattern: "",
                index: [0; MAX_RANK],
                rank: 0,
                level: None,
            }),
        }
    }

    /// Empties the list.
    pub fn clear(&mut self) {
        self.list.clear();
    }

    /// Adds an alarm; one past the room for `N` is dropped, which the
    /// generated code, sized for the most there can be, never does.
    ///
    /// # Arguments
    ///
    /// * `pattern` - The value's name, `[]` where each index goes.
    /// * `index`   - Its indices, at most [`MAX_RANK`] of them.
    /// * `level`   - Its level, `None` when it is absent or not valid.
    pub fn push(
        &mut self,
        pattern: &'static str,
        index: &[u32],
        level: Option<AlarmLevel>,
    ) {
        let Some(a) = self.list.next() else {
            return;
        };
        let rank = index.len().min(MAX_RANK);
        a.pattern = pattern;
        a.index[..rank].copy_from_slice(&index[..rank]);
        a.rank = rank as u8;
        a.level = level;
    }

    /// Gives the alarms.
    ///
    /// # Returns
    ///
    /// Those added since the list was made or last emptied.
    pub fn as_slice(&self) -> &[Alarm] {
        self.list.as_slice()
    }

    /// The most severe level among the values present, if any is.
    ///
    /// # Returns
    ///
    /// The level, or `None` if no value has one.
    pub fn worst(&self) -> Option<AlarmLevel> {
        self.as_slice().iter().filter_map(|a| a.level).max()
    }
}

/// `name=level` for each alarm, `none` when the value is absent, as every
/// runtime writes it.
impl<const N: usize> fmt::Display for Alarms<N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_alarms(self.as_slice().iter().map(|a| (a.name(), a.level)), f)
    }
}

/// Writes alarms as [`Alarms`] describes them, `name=level` (`none` when
/// the value is absent) for each, separated by `, `: for alarms whose
/// values are named at run time, such as Python's.
///
/// # Arguments
///
/// * `alarms` - Each alarm's name and level.
/// * `f`      - Where they are written.
///
/// # Returns
///
/// `Ok(())` once they are written.
///
/// # Errors
///
/// Fails if `f` does.
pub fn write_alarms<W: fmt::Write + ?Sized, D: fmt::Display>(
    alarms: impl IntoIterator<Item = (D, Option<AlarmLevel>)>,
    f: &mut W,
) -> fmt::Result {
    write_joined(alarms, f, |f, (name, level)| match level {
        Some(l) => write!(f, "{name}={l}"),
        None => write!(f, "{name}={DESCRIBE_NONE}"),
    })
}

/// What an alarm monitor keeps for one parameter: whether it is in alarm,
/// its runs of samples in and out of alarm, and its last `H` values and
/// their times, for change ranges.
pub type AlarmState<const H: usize> = AlarmStateIn<[f64; H]>;

/// An [`AlarmState`] that keeps its samples in `S`: an array, as
/// `AlarmState`'s are, or vectors sized when it is made, for runtimes
/// that know how many samples to keep only then, such as Python's.
#[derive(Debug, Clone, Copy)]
pub struct AlarmStateIn<S> {
    /// The runs of samples in and out of alarm, the level reported and
    /// where the samples are in the ring: what C's alarm state holds.
    core: crate::flat::algorithm::AlarmState,
    /// The last samples' values, a ring.
    values: S,
    /// Their times, in seconds.
    times: S,
}

impl<const H: usize> Default for AlarmState<H> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const H: usize> AlarmState<H> {
    /// Creates the state of a parameter not in alarm, with no samples.
    ///
    /// # Returns
    ///
    /// The state.
    pub fn new() -> Self {
        Self::with_storage([0.0; H], [0.0; H])
    }
}

impl<S: AsRef<[f64]> + AsMut<[f64]>> AlarmStateIn<S> {
    /// Creates the state of a parameter not in alarm, with no samples,
    /// keeping as many samples as its storage holds.
    ///
    /// # Arguments
    ///
    /// * `values` - Where the samples' values go.
    /// * `times`  - Where their times go: as many as `values`.
    ///
    /// # Returns
    ///
    /// The state.
    pub fn with_storage(values: S, times: S) -> Self {
        Self {
            core: Default::default(),
            values,
            times,
        }
    }

    /// Gives the level last reported.
    ///
    /// # Returns
    ///
    /// The level, 0 for none.
    pub fn level(&self) -> u8 {
        self.core.level as u8
    }

    /// Gives the runs of samples in and out of alarm.
    ///
    /// # Returns
    ///
    /// The samples in alarm in a row, and those out of alarm in a row.
    pub fn runs(&self) -> (u32, u32) {
        (self.core.violations, self.core.conformances)
    }

    /// Gives the samples kept, for change ranges.
    ///
    /// # Returns
    ///
    /// Each sample's value and time, the oldest first.
    pub fn samples(&self) -> impl Iterator<Item = (f64, f64)> + '_ {
        let (h, len, next) =
            (self.values.as_ref().len(), self.core.len, self.core.next);
        (0..len).map(move |j| {
            let i = (next + h - len + j) % h;
            (self.values.as_ref()[i], self.times.as_ref()[i])
        })
    }

    /// Takes a sample's own level and decides the level to report: an
    /// alarm is raised after `min_violations` samples in a row are in
    /// alarm, and cleared after `min_conformance` in a row are not; in
    /// between, the last level raised stands.
    ///
    /// # Arguments
    ///
    /// * `level`           - The sample's own level, 0 for none.
    /// * `min_violations`  - The samples in alarm in a row that raise it.
    /// * `min_conformance` - The samples out of alarm in a row that clear
    ///                       it.
    ///
    /// # Returns
    ///
    /// The level to report, 0 for none.
    pub fn update(
        &mut self,
        level: u8,
        min_violations: u32,
        min_conformance: u32,
    ) -> u8 {
        let l = i32::from(level);
        self.core.update(l, min_violations, min_conformance) as u8
    }

    /// Takes a sample's own level and decides the level to report, as
    /// [`AlarmStateIn::update`] does, remembering which of the alarm's
    /// definitions gave the sample its level when it is in alarm and the
    /// level reported is raised, for `--resolve-open
    /// context-held-alarm:alarm-state`.
    ///
    /// # Arguments
    ///
    /// * `level`           - The sample's own level, 0 for none.
    /// * `min_violations`  - The samples in alarm in a row that raise it.
    /// * `min_conformance` - The samples out of alarm in a row that clear
    ///                       it.
    /// * `arm`             - The definition that gave the sample its
    ///                       level: a ContextAlarm's place among the
    ///                       alarm's, from 0, or their count for the
    ///                       DefaultAlarm.
    ///
    /// # Returns
    ///
    /// The level to report, 0 for none.
    pub fn update_from(
        &mut self,
        level: u8,
        min_violations: u32,
        min_conformance: u32,
        arm: u32,
    ) -> u8 {
        let l = i32::from(level);
        self.core
            .update_from(l, min_violations, min_conformance, arm) as u8
    }

    /// Says whether a definition of the alarm holds the alarm raised and
    /// still waits for in-limits samples, as
    /// [`crate::flat::algorithm::AlarmState::holds`] says.
    ///
    /// # Arguments
    ///
    /// * `arm`             - The definition: a ContextAlarm's place among
    ///                       the alarm's, from 0, or their count for the
    ///                       DefaultAlarm.
    /// * `min_conformance` - Its minConformance.
    ///
    /// # Returns
    ///
    /// Whether it holds the alarm.
    pub fn holds(&self, arm: u32, min_conformance: u32) -> bool {
        self.core.holds(arm, min_conformance)
    }

    /// Works out how much a value changed since an earlier sample, as a
    /// change range's rule says.
    ///
    /// # Arguments
    ///
    /// * `x`    - The value.
    /// * `t`    - Its time, in seconds.
    /// * `rule` - How the change is worked out: its `span`, how many
    ///            samples back the earlier one is, is 1 to the most kept.
    ///
    /// # Returns
    ///
    /// The change, or why there is none (see [`Delta`]).
    pub fn change(&self, x: f64, t: f64, rule: ChangeRule) -> Delta {
        let (v, ts) = (self.values.as_ref(), self.times.as_ref());
        self.core.change(v, ts, x, t, rule)
    }

    /// Remembers a sample, for change ranges, forgetting the oldest once
    /// `H` are kept.
    ///
    /// # Arguments
    ///
    /// * `x` - The value.
    /// * `t` - Its time, in seconds.
    pub fn push(&mut self, x: f64, t: f64) {
        let (v, ts) = (self.values.as_mut(), self.times.as_mut());
        self.core.push(v, ts, x, t);
    }
}

/// How a PCM stream's levels become data bits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Pcm {
    /// The level is the bit.
    Nrzl,
    /// A one is a change of level.
    Nrzm,
    /// A zero is a change of level.
    Nrzs,
    /// Bi-phase-L (Manchester): each bit is two half bits, a one high then
    /// low and a zero low then high; the first half is the bit.
    BiphaseL,
    /// Bi-phase-M: a one has a change of level in mid bit.
    BiphaseM,
    /// Bi-phase-S: a zero has a change of level in mid bit.
    BiphaseS,
}

impl Pcm {
    /// Looks up a PCM type by its XTCE name.
    ///
    /// # Arguments
    ///
    /// * `name` - The name, such as `BiPhaseL`.
    ///
    /// # Returns
    ///
    /// The PCM type, or `None` for a name that is not one.
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "NRZL" => Self::Nrzl,
            "NRZM" => Self::Nrzm,
            "NRZS" => Self::Nrzs,
            "BiPhaseL" => Self::BiphaseL,
            "BiPhaseM" => Self::BiphaseM,
            "BiPhaseS" => Self::BiphaseS,
            _ => return None,
        })
    }
}

/// The parameters of a FixedFrameStream; see [`FrameSync`].
#[derive(Debug, Clone, Copy)]
pub struct FrameSpec<'a> {
    pub frame_bits: usize,
    /// The sync pattern's `pattern_bits` bits, right-aligned in bytes, most
    /// significant first; and the mask of the bits compared.
    pub pattern: &'a [u8],
    pub mask: &'a [u8],
    pub pattern_bits: u32,
    pub location: usize,
    pub max_errors: u32,
    pub aperture: usize,
    pub verify: u32,
    pub check: u32,
    /// With a `check` of 0, whether Check goes back to Lock at the time
    /// of the miss that took the stream there, so that the lock is never
    /// lost, as `--resolve-open check-zero:relock-at-once` reads it
    /// (incomplete 40); when false, it goes on to Search then
    /// (`search-at-once`). Any other `check` ignores it.
    pub check_relock: bool,
    /// Which frames are given, as `--resolve-open frames-given` reads it
    /// (undefined 188): under [`FramesGiven::Reject`] a frame whose
    /// pattern was found outside Lock stops the synchronizer once it is
    /// complete.
    pub frames_given: FramesGiven,
    pub invert_after: u64,
    /// How many times Verify fails, since the stream was last locked or
    /// inverted, before AutoInvert inverts it; 0 never.
    pub invert_fails: u32,
    /// Whether losing the lock undoes AutoInvert's inversion.
    pub invert_revert: bool,
    pub pcm: Pcm,
    pub inverted: bool,
    /// What `inverted` and AutoInvert invert, as `--resolve-open
    /// invert-target` reads it (undefined 29): the decoded bits when
    /// true (`decoded-bits`), the levels before decoding when false
    /// (`levels`).
    pub invert_bits: bool,
    /// Whether inverting the levels inverts an NRZ-M or NRZ-S stream's
    /// starting level with the rest, as `--resolve-open
    /// start-level:before-inversion` reads it (undefined 184), rather than
    /// leaving it as it is after every inversion (`after-inversion`).
    pub invert_start: bool,
    /// Whether an NRZ-M or NRZ-S stream's starting level is 1, as
    /// `--resolve-open start-level-value:one` reads it (undefined 29),
    /// not 0 (`zero`).
    pub start_one: bool,
}

impl FrameSpec<'_> {
    /// Gives how many bits a synchronizer of the stream keeps, as the
    /// generated stream types size it: enough for its state machine to
    /// look as far ahead as it does.
    ///
    /// # Returns
    ///
    /// The bits.
    pub fn kept_bits(&self) -> usize {
        frame_sync_bits(
            self.frame_bits,
            self.pattern_bits as usize,
            self.location,
            self.aperture,
            self.verify as usize,
        )
    }
}

/// Gives how many bits a FixedFrameStream's synchronizer keeps: enough
/// for its state machine to look as far ahead as it does. Generated code,
/// the run-time codec and [`FrameSpec::kept_bits`] all size it with this.
///
/// # Arguments
///
/// * `frame_bits`   - The bits of a frame.
/// * `pattern_bits` - The bits of its sync pattern.
/// * `location`     - Where in the frame the pattern is, in bits.
/// * `aperture`     - How many bits either way the pattern may be found.
/// * `verify`       - The frames in a row that verify a lock, after the
///                    one Search found.
///
/// # Returns
///
/// The bits.
pub const fn frame_sync_bits(
    frame_bits: usize,
    pattern_bits: usize,
    location: usize,
    aperture: usize,
    verify: usize,
) -> usize {
    // Verify keeps the frame Search found and the `verify` after it.
    let frames = if verify < 1 { 2 } else { verify + 1 };
    (frames + 2) * frame_bits + 2 * aperture + location + pattern_bits + 16
}

/// Finds the frames of a FixedFrameStream in a stream of bytes, by the state
/// machine XTCE describes: in Search, it looks for the sync pattern at every
/// bit; in Verify, it needs `verify` frames in a row after the one Search found
/// whose patterns are where the frame length (give or take `aperture` bits)
/// says, then it locks, or with a `verify` of 0 locks on the pattern Search
/// found.  It gives the frames `frames_given` says: those whose patterns it
/// found in Lock, and under [`FramesGiven::FromLockingFrame`] the frame whose
/// pattern took it into Lock, each once the place of the pattern after it has
/// come; under [`FramesGiven::Reject`] a frame found outside Lock stops it.  In
/// Lock, a missed pattern sends it to Check, where `check` good patterns in a
/// row lock it again and a missed one sends it back to Search; a `check` of 0
/// goes back to Lock, or on to Search, at once, as `check_relock`
/// says.  Searching `invert_after` bits (when not 0) without finding a pattern
/// inverts the bits, as does failing Verify `invert_fails` times (when not 0)
/// since the stream was last locked or inverted; with `invert_revert`, losing
/// the lock undoes the inversion.  It keeps up to `BITS` bits and gives frames
/// of `BYTES` bytes; the generated stream types choose both.
pub type FrameSync<'a, const BITS: usize, const BYTES: usize> =
    FrameSyncIn<'a, [u8; BITS], [u8; BYTES]>;

/// A [`FrameSync`] that keeps its bits in `B` and its frame in `F`, which
/// may be arrays, as `FrameSync`'s are, or vectors sized when it is made,
/// for runtimes whose streams are sized only then, such as Python's.
#[derive(Debug, Clone)]
pub struct FrameSyncIn<'a, B, F> {
    /// The stream's parameters.
    spec: FrameSpec<'a>,
    /// The state between pushes, which [`Frames`] runs on.
    state: FrameState,
    /// The bits kept, one per byte.
    bits: B,
    /// The InvertAlgorithm, or `None` to complement bits.
    invert: Option<BitInvert>,
    /// Where a frame's bytes are built.
    frame: F,
}

/// A FromBinaryTransformAlgorithm that makes bytes: given the bytes on
/// the wire, puts what it makes of the first of them into the second
/// argument and gives how many it took and how many it made (more than the
/// second argument holds when they don't fit, having written nothing), or
/// None if it can't.
pub type BinaryFromFn = fn(&[u8], &mut [u8]) -> Option<(usize, usize)>;

/// A ToBinaryTransformAlgorithm that makes bytes of bytes: puts what it
/// makes of the bytes given into the second argument, and gives how many
/// bytes that is (more than the second argument holds when it doesn't fit,
/// having written nothing), or None if it can't.
pub type BinaryToFn = fn(&[u8], &mut [u8]) -> Option<usize>;

/// A FromBinaryTransformAlgorithm that makes a time: given the bytes on
/// the wire, gives how many of them it took and the time they hold, in
/// seconds, or None if it can't.
pub type TimeFromFn = fn(&[u8]) -> Option<(usize, f64)>;

/// A ToBinaryTransformAlgorithm that encodes a time, in seconds: puts its
/// bytes into the second argument and gives how many it wrote (more than
/// it holds when they don't fit, having written nothing), or None if it
/// can't.
pub type TimeToFn = fn(f64, &mut [u8]) -> Option<usize>;

#[cfg(feature = "alloc")]
/// Reads binary data that a transform decodes, as
/// [`BitReader::binary_from`] does.
///
/// # Arguments
///
/// * `r`     - The reader, at the field.
/// * `f`     - The transform, or `None` if the document gives only the
///             other direction.
/// * `raw`   - The encoded size in bytes, or `None` for the rest of the
///             packet.
/// * `cap`   - The most bytes the decoded data may take.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The decoded bytes.
///
/// # Errors
///
/// As [`BitReader::binary_from`].
pub fn read_binary_from(
    r: &mut BitReader<'_>,
    f: Option<BinaryFromFn>,
    raw: Option<usize>,
    cap: usize,
    field: &'static str,
) -> Result<Vec<u8>> {
    read_binary_from_by(r, f, raw, cap, field)
}

#[cfg(feature = "alloc")]
/// Reads binary data that a transform decodes, as [`read_binary_from`]
/// does, with any function or closure of the same form as the transform.
///
/// # Arguments
///
/// * `r`     - The reader, at the field.
/// * `f`     - The transform, or `None` if the document gives only the
///             other direction.
/// * `raw`   - The encoded size in bytes, or `None` for the rest of the
///             packet.
/// * `cap`   - The most bytes the decoded data may take.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The decoded bytes.
///
/// # Errors
///
/// As [`BitReader::binary_from`].
pub fn read_binary_from_by<F>(
    r: &mut BitReader<'_>,
    f: Option<F>,
    raw: Option<usize>,
    cap: usize,
    field: &'static str,
) -> Result<Vec<u8>>
where
    F: FnOnce(&[u8], &mut [u8]) -> Option<(usize, usize)>,
{
    let mut out = vec![0u8; cap];
    let n = r.binary_from_by(f, raw, &mut out, field)?;
    out.truncate(n);
    Ok(out)
}

/// Keeps the bytes on the wire of data a transform decodes or encodes,
/// for a comparison of its raw value: replaces what `dst` holds with them.
///
/// # Arguments
///
/// * `dst`   - Where the raw value is kept.
/// * `src`   - The bytes on the wire.
/// * `field` - The field's name, for errors.
///
/// # Errors
///
/// `TooLong`, if `dst` can't hold them.
pub fn keep_bytes<const N: usize>(
    dst: &mut FixedBytes<N>,
    src: &[u8],
    field: &'static str,
) -> Result<()> {
    dst.clear();
    ByteSink::append(dst, src, field)
}

/// Reads binary data that the transform `f` decodes into a fixed-capacity
/// vector.
pub fn read_fixed_binary_from<const N: usize>(
    r: &mut BitReader<'_>,
    f: Option<BinaryFromFn>,
    raw: Option<usize>,
    field: &'static str,
) -> Result<FixedBytes<N>> {
    read_fixed_binary_from_by(r, f, raw, field)
}

/// Reads binary data that a transform decodes into a fixed-capacity
/// vector, as [`read_fixed_binary_from`] does, with any function or
/// closure of the same form as the transform.
///
/// # Arguments
///
/// * `r`     - The reader, at the field.
/// * `f`     - The transform, or `None` if the document gives only the
///             other direction.
/// * `raw`   - The encoded size in bytes, or `None` for the rest of the
///             packet.
/// * `field` - The field's name, for errors.
///
/// # Returns
///
/// The decoded bytes.
///
/// # Errors
///
/// As [`BitReader::binary_from`].
pub fn read_fixed_binary_from_by<const N: usize, F>(
    r: &mut BitReader<'_>,
    f: Option<F>,
    raw: Option<usize>,
    field: &'static str,
) -> Result<FixedBytes<N>>
where
    F: FnOnce(&[u8], &mut [u8]) -> Option<(usize, usize)>,
{
    let mut out = FixedBytes::<N>::new();
    out.fill(|b| r.binary_from_by(f, raw, b, field))?;
    Ok(out)
}

/// An InvertAlgorithm: once AutoInvert has inverted the stream, what a
/// decoded bit is, in place of its complement, under `--resolve-open
/// invert-target:decoded-bits`, or what a level of the line is, in place
/// of its inversion, before the levels are decoded, under `levels`: 0 or
/// 1, or `None` if it can't say.  An answer of `None`, or of anything but
/// 0 or 1, stops the synchronizer with a [`SyncError`].
pub type BitInvert = fn(u8) -> Option<u8>;

/// A CustomStream's DecodingAlgorithm: gives `out` the decoded bytes of
/// the next bytes of the encoded stream, in pieces of any size, and
/// returns true, or returns false if it can't decode them, which stops
/// the stream with a `DecodeFailed`.
pub type StreamDecode = fn(&[u8], &mut dyn FnMut(&[u8])) -> bool;

/// The highest alarm level, `severe`: a custom alarm algorithm gives a
/// level from 0 (normal) to this.
pub const MAX_ALARM_LEVEL: u8 = 5;

/// Checks the level a custom alarm algorithm gave.
///
/// # Arguments
///
/// * `field`     - The name of the value whose alarm it is, for errors.
/// * `algorithm` - The algorithm's name, for errors.
/// * `level`     - The level it gave.
///
/// # Returns
///
/// The level.
///
/// # Errors
///
/// `AlarmLevel`, naming the value and the algorithm, when the level is
/// above [`MAX_ALARM_LEVEL`], and so no alarm level.
pub fn alarm_level(
    field: &'static str,
    algorithm: &'static str,
    level: u8,
) -> Result<u8> {
    if level > MAX_ALARM_LEVEL {
        return Err(PacketError::AlarmLevel {
            field,
            algorithm,
            level,
        });
    }
    Ok(level)
}

/// What an application's function gave that a front end takes as an
/// integer of any size, such as a Python `int`, and that the runtime
/// takes as a byte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum HookAnswer {
    /// What an InvertAlgorithm answered, given the bit or level `given`:
    /// 0 or 1.
    Invert {
        /// The bit or level it was given.
        given: u8,
    },
    /// The level a custom alarm algorithm gave: 0 (normal) to 5
    /// (severe).
    AlarmLevel,
}

/// Why an answer of an application's function that a front end took as
/// an integer of any size can't be held in the byte the runtime takes:
/// it is below 0 or above 255.  Its message, worded for Python, the
/// front end whose functions give such integers, says what the function
/// must answer instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WideAnswer {
    /// What the function was asked.
    pub of: HookAnswer,
    /// What it answered.
    pub answer: i64,
}

impl fmt::Display for WideAnswer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let v = self.answer;
        match self.of {
            HookAnswer::Invert { given } => write!(
                f,
                "an InvertAlgorithm's function, given {given}, answered {v}, \
                 which is no bit or level: it must answer 0 or 1, or None if \
                 it can't say"
            ),
            HookAnswer::AlarmLevel => write!(
                f,
                "a custom alarm algorithm's function gave the level {v}, \
                 which is no alarm level: it must give a level from 0 \
                 (normal) to 5 (severe), or None if it can't give one"
            ),
        }
    }
}

/// Takes an answer of an application's function, given as an integer of
/// any size, as the byte the runtime takes, which checks it further: an
/// InvertAlgorithm's must then be 0 or 1 (`InvertAnswer`), and an alarm
/// level at most 5 ([`alarm_level`]).  The front ends whose functions
/// give such integers, the Python bridges, call this rather than check
/// the answer themselves, so that the check and its message are in one
/// place.
///
/// # Arguments
///
/// * `of`     - What the function was asked.
/// * `answer` - What it answered.
///
/// # Returns
///
/// The answer as a byte.
///
/// # Errors
///
/// [`WideAnswer`], whose message says what the function must answer,
/// when the answer is below 0 or above 255.
pub fn hook_byte(
    of: HookAnswer,
    answer: i64,
) -> core::result::Result<u8, WideAnswer> {
    u8::try_from(answer).map_err(|_| WideAnswer { of, answer })
}

impl<'a, const BITS: usize, const BYTES: usize> FrameSync<'a, BITS, BYTES> {
    /// Creates a synchronizer in Search, with no bits.
    ///
    /// # Arguments
    ///
    /// * `spec` - The stream's parameters.
    ///
    /// # Returns
    ///
    /// The synchronizer, complementing bits or inverting levels, as the
    /// spec's `invert_bits` says, when AutoInvert inverts.
    pub fn new(spec: FrameSpec<'a>) -> Self {
        Self::with_storage(spec, [0; BITS], [0; BYTES])
    }
}

impl<'a, B, F> FrameSyncIn<'a, B, F>
where
    B: AsRef<[u8]> + AsMut<[u8]>,
    F: AsRef<[u8]> + AsMut<[u8]>,
{
    /// The synchronizer, giving bits or levels, as the spec's
    /// `invert_bits` says, to `f` rather than complementing or inverting
    /// them once AutoInvert inverts the stream.
    pub fn with_invert(mut self, f: BitInvert) -> Self {
        self.invert = Some(f);
        self
    }

    /// Creates a synchronizer in Search, with no bits, in storage of the
    /// caller's.
    ///
    /// # Arguments
    ///
    /// * `spec`  - The stream's parameters.
    /// * `bits`  - Where it keeps bits, one per byte: as many as the
    ///             generator's stream types keep.
    /// * `frame` - Where it puts a frame: `(frame_bits + 7) / 8` bytes.
    ///
    /// # Returns
    ///
    /// The synchronizer, complementing bits or inverting levels, as the
    /// spec's `invert_bits` says, when AutoInvert inverts.
    pub fn with_storage(spec: FrameSpec<'a>, bits: B, frame: F) -> Self {
        Self {
            spec,
            state: FrameState::new(Line::of(
                spec.pcm,
                spec.inverted,
                spec.invert_bits,
                spec.invert_start,
                spec.start_one,
            )),
            bits,
            invert: None,
            frame,
        }
    }

    /// Takes the next bytes of the stream, and gives `f` each frame they
    /// complete (its bits padded with zeros).
    ///
    /// # Arguments
    ///
    /// * `data` - The next bytes, most significant bit first.
    /// * `f`    - Called with each frame.
    ///
    /// # Errors
    ///
    /// What [`FrameSyncIn::push_inverting`] gives.
    pub fn push(
        &mut self,
        data: &[u8],
        f: impl FnMut(&[u8]),
    ) -> core::result::Result<(), SyncError> {
        match self.invert {
            Some(inv) => self.push_inverting(data, Some(&inv), f),
            None => self.push_inverting(data, None::<&BitInvert>, f),
        }
    }

    /// Gives where the synchronizer stands: its state, how far Verify or
    /// Check has got, whether AutoInvert has inverted the stream, and how
    /// many times it has entered each state.
    ///
    /// # Returns
    ///
    /// The status.
    pub fn status(&self) -> SyncStatus {
        self.state.status()
    }

    /// Takes the next bytes of the stream, as [`FrameSyncIn::push`] does,
    /// with any function or closure as the InvertAlgorithm in place of the
    /// synchronizer's own.
    ///
    /// # Arguments
    ///
    /// * `data`   - The next bytes, most significant bit first.
    /// * `invert` - What a bit or a level is once AutoInvert inverts the
    ///              stream, as [`BitInvert`] says, or `None` to complement
    ///              or invert it.
    /// * `f`      - Called with each frame.
    ///
    /// # Errors
    ///
    /// An [`SyncError`] when the InvertAlgorithm gives no answer, or
    /// one that is neither 0 nor 1, which stops the synchronizer: the
    /// bytes after the one it was taking are not taken, and the frames
    /// they would complete are not given.
    pub fn push_inverting<I: Fn(u8) -> Option<u8>>(
        &mut self,
        data: &[u8],
        invert: Option<&I>,
        mut f: impl FnMut(&[u8]),
    ) -> core::result::Result<(), SyncError> {
        Frames {
            spec: &self.spec,
            st: &mut self.state,
            bits: self.bits.as_mut(),
            frame: self.frame.as_mut(),
            invert: invert.map(|i| i as Invert<'_>),
        }
        .push(data, &mut f)
    }
}

/// The parameters of a VariableFrameStream; see [`FlagSync`].
#[derive(Debug, Clone, Copy)]
pub struct FlagSpec {
    pub flag_bits: u32,
    pub flag_ones: bool,
    pub max_bits: usize,
    pub pcm: Pcm,
    pub inverted: bool,
    /// Whether `inverted` complements the decoded bits
    /// (`--resolve-open invert-target:decoded-bits`), not the levels
    /// before decoding (`levels`).
    pub invert_bits: bool,
    /// Whether inverting the levels inverts an NRZ-M or NRZ-S stream's
    /// starting level too (`--resolve-open
    /// start-level:before-inversion`), not leaves it as it is after the
    /// inversion (`after-inversion`).
    pub invert_start: bool,
    /// Whether an NRZ-M or NRZ-S stream's starting level is 1, as
    /// `--resolve-open start-level-value:one` reads it (undefined 29),
    /// not 0 (`zero`).
    pub start_one: bool,
    /// What is done with a frame of more than `max_bits`, as
    /// `--resolve-open frame-too-long` reads it (undefined 193): under
    /// [`LongFrames::Reject`] the input completing it stops the
    /// synchronizer; under [`LongFrames::Truncate`] its first `max_bits`
    /// are given.
    pub too_long: LongFrames,
}

impl FlagSpec {
    /// Gives how many bits a synchronizer of the stream keeps, as the
    /// generated stream types size it: a frame's, with a flag after it.
    ///
    /// # Returns
    ///
    /// The bits.
    pub fn kept_bits(&self) -> usize {
        flag_sync_bits(self.max_bits, self.flag_bits as usize)
    }
}

/// Gives how many bits a VariableFrameStream's synchronizer keeps: a
/// frame's, with a flag after it. Generated code, the run-time codec and
/// [`FlagSpec::kept_bits`] all size it with this.
///
/// # Arguments
///
/// * `max_bits`  - The most bits of a frame.
/// * `flag_bits` - The bits of a flag.
///
/// # Returns
///
/// The bits.
pub const fn flag_sync_bits(max_bits: usize, flag_bits: usize) -> usize {
    max_bits + flag_bits + 2
}

/// Finds the frames of a VariableFrameStream in a stream of bytes: frames
/// lie between flags, each `flag_bits` ones (or zeros, unless `flag_ones`)
/// with a bit of the other kind on either side, and a bit of the other kind
/// is stuffed into a frame after `flag_bits - 1` in a row, which this
/// removes.  More than `flag_bits` in a row abort the frame; frames are
/// found again from the next flag.  A frame of more than `max_bits` is cut
/// to its first `max_bits` or refused, as the spec's `too_long` says.  It
/// keeps up to `BITS` bits (`max_bits + flag_bits + 2`) and gives frames of
/// up to `BYTES` bytes.
pub type FlagSync<const BITS: usize, const BYTES: usize> =
    FlagSyncIn<[u8; BITS], [u8; BYTES]>;

/// A [`FlagSync`] that keeps its bits in `B` and its frame in `F`, which
/// may be arrays, as `FlagSync`'s are, or vectors sized when it is made,
/// for runtimes whose streams are sized only then, such as Python's.
#[derive(Debug, Clone)]
pub struct FlagSyncIn<B, F> {
    /// The stream's parameters.
    spec: FlagSpec,
    /// The state between pushes, which [`Flags`] runs on.
    state: FlagState,
    /// The bits kept, one per byte.
    bits: B,
    /// Where a frame's bytes are built.
    frame: F,
}

impl<const BITS: usize, const BYTES: usize> FlagSync<BITS, BYTES> {
    /// Creates a synchronizer hunting for a flag.
    ///
    /// # Arguments
    ///
    /// * `spec` - The stream's parameters.
    ///
    /// # Returns
    ///
    /// The synchronizer.
    pub fn new(spec: FlagSpec) -> Self {
        Self::with_storage(spec, [0; BITS], [0; BYTES])
    }
}

impl<B, F> FlagSyncIn<B, F>
where
    B: AsRef<[u8]> + AsMut<[u8]>,
    F: AsRef<[u8]> + AsMut<[u8]>,
{
    /// Creates a synchronizer hunting for a flag, in storage of the
    /// caller's.
    ///
    /// # Arguments
    ///
    /// * `spec`  - The stream's parameters.
    /// * `bits`  - Where it keeps a frame's bits, one per byte:
    ///             `max_bits + flag_bits + 2`.
    /// * `frame` - Where it puts a frame: `(max_bits + 8) / 8` bytes.
    ///
    /// # Returns
    ///
    /// The synchronizer.
    pub fn with_storage(spec: FlagSpec, bits: B, frame: F) -> Self {
        Self {
            spec,
            state: FlagState::new(Line::of(
                spec.pcm,
                spec.inverted,
                spec.invert_bits,
                spec.invert_start,
                spec.start_one,
            )),
            bits,
            frame,
        }
    }

    /// Takes the next bytes of the stream, and gives `f` each frame they
    /// complete (its bits padded with zeros).
    ///
    /// # Arguments
    ///
    /// * `data` - The next bytes, most significant bit first.
    /// * `f`    - Called with each frame.
    ///
    /// # Errors
    ///
    /// [`SyncError::TooLong`] where the bytes complete a frame of more
    /// than `max_bits` and the spec's `too_long` is
    /// [`LongFrames::Reject`], which stops it: the bits after the one
    /// that ended the frame are not taken.
    pub fn push(
        &mut self,
        data: &[u8],
        mut f: impl FnMut(&[u8]),
    ) -> core::result::Result<(), SyncError> {
        Flags {
            spec: &self.spec,
            st: &mut self.state,
            bits: self.bits.as_mut(),
            frame: self.frame.as_mut(),
        }
        .push(data, &mut f)
    }
}

/// The validity of one field: whether its parameter's ValidityCondition
/// holds, or `None` when the field, or a value the condition reads, is
/// absent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Validity {
    /// The field's name.
    pub field: &'static str,
    /// Whether the condition holds.
    pub valid: Option<bool>,
}

/// The validity of a packet's fields that have a ValidityCondition, at
/// most `N` of them.
#[derive(Debug, Clone, Copy)]
pub struct Validities<const N: usize> {
    /// The fields' validity.
    list: Bounded<Validity, N>,
}

impl<const N: usize> Default for Validities<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> Validities<N> {
    /// Creates an empty list.
    ///
    /// # Returns
    ///
    /// The list, with room for `N` fields.
    pub fn new() -> Self {
        Self {
            list: Bounded::new(Validity {
                field: "",
                valid: None,
            }),
        }
    }

    /// Adds a field's validity.
    ///
    /// # Arguments
    ///
    /// * `field` - The field's name.
    /// * `valid` - Whether its condition holds, `None` if that can't be
    ///             told.
    ///
    /// # Panics
    ///
    /// If the list already holds `N`.
    pub fn push(&mut self, field: &'static str, valid: Option<bool>) {
        self.list.push(Validity { field, valid });
    }

    /// Gives the fields' validity.
    ///
    /// # Returns
    ///
    /// Each field's, in the packet's order.
    pub fn as_slice(&self) -> &[Validity] {
        self.list.as_slice()
    }
}

/// `field=valid`, `field=invalid` or `field=none` for each field, as every
/// runtime writes it.
impl<const N: usize> fmt::Display for Validities<N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_validity(self.as_slice().iter().map(|v| (v.field, v.valid)), f)
    }
}

/// Writes fields' validity as [`Validities`] describes it, `field=valid`,
/// `field=invalid` or `field=none` (when it can't be told) for each,
/// separated by `, `: for fields named at run time, such as Python's.
///
/// # Arguments
///
/// * `items` - Each field's name and validity.
/// * `f`     - Where they are written.
///
/// # Returns
///
/// `Ok(())` once they are written.
///
/// # Errors
///
/// Fails if `f` does.
pub fn write_validity<'a, W: fmt::Write + ?Sized>(
    items: impl IntoIterator<Item = (&'a str, Option<bool>)>,
    f: &mut W,
) -> fmt::Result {
    write_joined(items, f, |f, (field, valid)| {
        write!(f, "{field}={}", validity_name(valid))
    })
}

/// Names a field's validity as every runtime writes it.
///
/// # Arguments
///
/// * `valid` - Whether its ValidityCondition holds, `None` if that can't be
///             told.
///
/// # Returns
///
/// `valid`, `invalid` or `none`.
pub fn validity_name(valid: Option<bool>) -> &'static str {
    match valid {
        Some(true) => "valid",
        Some(false) => "invalid",
        None => DESCRIBE_NONE,
    }
}

/// Why an algorithm's output has no value of its parameter's type, under
/// tcs-xtce's `--resolve-open algorithm-output:typed`. Each is named as
/// the [`PacketError`] of the same failure in decoding is.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputError {
    /// Rounded, the value is outside the integer type's range, or isn't a
    /// number.
    OutOfRange,
    /// Rounded, the value is one that no label of the enumeration lists.
    InvalidValue,
    /// The output parameter type's calibrator, which the double goes
    /// through under `--resolve-open algorithm-output-value:raw`, gives no
    /// value: it is outside a spline's points, or no context calibrator's
    /// criteria hold.
    Calibration,
    /// An operation computing the value is one XTCE leaves undefined,
    /// such as `/` by 0, under `--resolve-open
    /// undefined-arithmetic:runtime-error` (undefined 47).
    Undefined,
}

impl OutputError {
    /// Every failure of an output, in the order of the enum: a variant
    /// added to it must be added here, which `from_kind` and the bridges'
    /// tests read.
    pub const ALL: [Self; 4] = [
        Self::OutOfRange,
        Self::InvalidValue,
        Self::Calibration,
        Self::Undefined,
    ];

    /// Names the failure as [`PacketError::kind`] names the same one.
    ///
    /// # Returns
    ///
    /// `OutOfRange`, `InvalidValue`, `Calibration` or `Undefined`.
    pub fn kind(self) -> &'static str {
        match self {
            Self::OutOfRange => "OutOfRange",
            Self::InvalidValue => "InvalidValue",
            Self::Calibration => "Calibration",
            Self::Undefined => "Undefined",
        }
    }

    /// Finds the failure that [`OutputError::kind`] names so.
    ///
    /// # Arguments
    ///
    /// * `kind` - The name, such as `OutOfRange`.
    ///
    /// # Returns
    ///
    /// The failure, or `None` if no failure of an output has that name.
    pub fn from_kind(kind: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|e| e.kind() == kind)
    }
}

/// The value of an algorithm's output: a double, as every output was
/// before `--resolve-open algorithm-output` and is under its `double`
/// reading, or, under `typed`, a value of its parameter's type.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Derived<'a> {
    /// No value: an input is absent, or a custom algorithm's function
    /// isn't set or gives none.
    Absent,
    /// A double: the output of a float parameter, or of any parameter
    /// under `algorithm-output:double`.
    Float(f64),
    /// An integer parameter's output, rounded and in its type's range.
    Int(i128),
    /// An enumerated parameter's output: its value, rounded, and the
    /// label that lists it.
    Enum(i64, &'a str),
    /// A boolean parameter's output: true for any value but 0 (and NaN,
    /// which fails).
    Bool(bool),
    /// No value, as the double the algorithm gave isn't one of its
    /// parameter's type.
    Failed(OutputError),
}

impl<'a> Derived<'a> {
    /// Gives a double output, or none.
    ///
    /// # Arguments
    ///
    /// * `x` - The double, or `None` when the output has no value.
    ///
    /// # Returns
    ///
    /// `Float`, or `Absent`.
    pub fn float(x: Option<f64>) -> Self {
        x.map_or(Self::Absent, Self::Float)
    }

    /// Says whether the output has a value.
    ///
    /// # Returns
    ///
    /// False when it is `Absent` or `Failed`.
    pub fn present(&self) -> bool {
        !matches!(self, Self::Absent | Self::Failed(_))
    }
}

/// `none` for an absent output, the value as every runtime describes it,
/// or `error(<kind>)` for a failed one, as every runtime writes it.
impl fmt::Display for Derived<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_derived(*self, f)
    }
}

/// Writes an algorithm's output as every runtime describes it: `none`
/// when it is absent, a double as [`describe_f64`] writes it, an integer
/// in decimal, an enumeration's label, `true` or `false`, and
/// `error(OutOfRange)`, `error(InvalidValue)` or `error(Calibration)` when
/// it failed.
///
/// # Arguments
///
/// * `v` - The output.
/// * `f` - Where it is written.
///
/// # Returns
///
/// `Ok(())` once it is written.
///
/// # Errors
///
/// Fails if `f` does.
pub fn write_derived<W: fmt::Write + ?Sized>(
    v: Derived<'_>,
    f: &mut W,
) -> fmt::Result {
    match v {
        Derived::Absent => f.write_str(DESCRIBE_NONE),
        Derived::Float(x) => write_double(x, f),
        Derived::Int(i) => write!(f, "{i}"),
        Derived::Enum(_, label) => f.write_str(label),
        Derived::Bool(b) => f.write_str(if b { "true" } else { "false" }),
        Derived::Failed(e) => write!(f, "error({})", e.kind()),
    }
}

/// Makes the double an algorithm gave its output, as `then` does, after
/// calibrating it, under `--resolve-open algorithm-output-value:raw`,
/// which takes it as the output parameter's raw value: its type's
/// calibrator gives the engineering value `then` takes.
///
/// # Arguments
///
/// * `x`    - The double, or `None` when the output has no value.
/// * `cal`  - The calibrator, from the raw value to the engineering value.
/// * `then` - Makes the engineering value the output, as
///            [`Derived::float`], [`derive_int`], [`derive_enum`] or
///            [`derive_bool`] does.
///
/// # Returns
///
/// What `then` makes of the calibrated value; `then(None)` when `x` is
/// `None`; `Failed(Undefined)` when an operation of the calibrator is
/// undefined; or `Failed(Calibration)` when the calibrator fails otherwise.
pub fn derive_calibrated<'a>(
    x: Option<f64>,
    cal: impl FnOnce(f64) -> Result<f64>,
    then: impl FnOnce(Option<f64>) -> Derived<'a>,
) -> Derived<'a> {
    match x.map(cal) {
        None => then(None),
        Some(Ok(y)) => then(Some(y)),
        Some(Err(PacketError::Undefined { .. })) => {
            Derived::Failed(OutputError::Undefined)
        }
        Some(Err(_)) => Derived::Failed(OutputError::Calibration),
    }
}

/// Makes the double an algorithm gave its output, as `then` does, or its
/// failure where an operation computing it was undefined, under
/// `--resolve-open undefined-arithmetic:runtime-error` (undefined 47).
///
/// # Arguments
///
/// * `x`    - The double, `None` when the output has no value, or the
///            error computing it gave.
/// * `then` - Makes the double the output, as [`Derived::float`],
///            [`derive_int`], [`derive_enum`], [`derive_bool`] or
///            [`derive_calibrated`] does.
///
/// # Returns
///
/// What `then` makes of the double; `Failed(Undefined)` for an
/// `Undefined` error; or `Absent` for any other.
pub fn derive_defined<'a>(
    x: Result<Option<f64>>,
    then: impl FnOnce(Option<f64>) -> Derived<'a>,
) -> Derived<'a> {
    match x {
        Ok(x) => then(x),
        Err(PacketError::Undefined { .. }) => {
            Derived::Failed(OutputError::Undefined)
        }
        Err(_) => Derived::Absent,
    }
}

/// Makes the double an algorithm gave an integer of its parameter's
/// type, as `algorithm-output:typed` does: rounded, then refused unless
/// it lies from `lo` to `hi`.
///
/// # Arguments
///
/// * `x`    - The double, or `None` when the output has no value.
/// * `lo`   - The least integer of the type, as the least double that
///            isn't below it, which an integer of the type is exactly.
/// * `hi`   - The greatest, as the greatest double that isn't above it.
/// * `mode` - How the double is rounded, as `--resolve-open
///            calibrated-rounding` says.
///
/// # Returns
///
/// `Int`; `Absent` when `x` is `None`; or `Failed(OutOfRange)` when the
/// rounded value is outside the range or isn't a number.
pub fn derive_int(
    x: Option<f64>,
    lo: f64,
    hi: f64,
    mode: Rounding,
) -> Derived<'static> {
    let Some(x) = x else {
        return Derived::Absent;
    };
    let r = rounded(x, mode);
    // NaN fails both, and the parser keeps the range inside i128's.
    if r >= lo && r <= hi {
        Derived::Int(r as i128)
    } else {
        Derived::Failed(OutputError::OutOfRange)
    }
}

/// Makes the double an algorithm gave a value of its enumerated
/// parameter's type, as `algorithm-output:typed` does: rounded, then
/// named by the first label whose values hold it.
///
/// # Arguments
///
/// * `x`      - The double, or `None` when the output has no value.
/// * `mode`   - How the double is rounded, as `--resolve-open
///              calibrated-rounding` says.
/// * `labels` - Each label's first value, last value and name, in the
///              order the enumeration lists them.
///
/// # Returns
///
/// `Enum`; `Absent` when `x` is `None`; or `Failed(InvalidValue)` when no
/// label lists the rounded value, or it isn't a number.
pub fn derive_enum<'a>(
    x: Option<f64>,
    mode: Rounding,
    labels: impl IntoIterator<Item = (i64, i64, &'a str)>,
) -> Derived<'a> {
    let Some(x) = x else {
        return Derived::Absent;
    };
    let r = rounded(x, mode);
    // 2^63, which no i64 reaches; a label's values are i64s.
    let top = 9223372036854775808.0;
    if !(r >= -top && r < top) {
        return Derived::Failed(OutputError::InvalidValue);
    }
    let v = r as i64;
    labels
        .into_iter()
        .find(|(lo, hi, _)| *lo <= v && v <= *hi)
        .map_or(Derived::Failed(OutputError::InvalidValue), |(_, _, l)| {
            Derived::Enum(v, l)
        })
}

/// Makes the double an algorithm gave a value of its boolean parameter's
/// type, as `algorithm-output:typed` does: true for any value but 0, as
/// MathOperation's logical operators take an operand and an integer
/// encoding a raw value; NaN, which is no number, is neither.
///
/// # Arguments
///
/// * `x` - The double, or `None` when the output has no value.
///
/// # Returns
///
/// `Bool`; `Absent` when `x` is `None`; or `Failed(InvalidValue)` when it
/// isn't a number.
pub fn derive_bool(x: Option<f64>) -> Derived<'static> {
    match x {
        None => Derived::Absent,
        Some(x) if x.is_nan() => Derived::Failed(OutputError::InvalidValue),
        Some(x) => Derived::Bool(x != 0.0),
    }
}

/// The output of one MathAlgorithm or CustomAlgorithm.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Output {
    /// The output's name.
    pub name: &'static str,
    /// Its value.
    pub value: Derived<'static>,
}

/// The outputs of the MathAlgorithms a packet evaluates, at most `N`.
#[derive(Debug, Clone, Copy)]
pub struct Outputs<const N: usize> {
    /// The outputs.
    list: Bounded<Output, N>,
}

impl<const N: usize> Default for Outputs<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> Outputs<N> {
    /// Creates an empty list of outputs.
    ///
    /// # Returns
    ///
    /// The list, with room for `N` outputs.
    pub fn new() -> Self {
        Self {
            list: Bounded::new(Output {
                name: "",
                value: Derived::Absent,
            }),
        }
    }

    /// Adds an output.
    ///
    /// # Arguments
    ///
    /// * `name`  - The output's name.
    /// * `value` - Its value.
    ///
    /// # Panics
    ///
    /// If the list already holds `N`.
    pub fn push(&mut self, name: &'static str, value: Derived<'static>) {
        self.list.push(Output { name, value });
    }

    /// Gives the outputs.
    ///
    /// # Returns
    ///
    /// Each output's, in the order the packet evaluates them.
    pub fn as_slice(&self) -> &[Output] {
        self.list.as_slice()
    }
}

/// `name=value` for each output, `none` when it is absent, as every runtime
/// writes it.
impl<const N: usize> fmt::Display for Outputs<N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_outputs(self.as_slice().iter().map(|o| (o.name, o.value)), f)
    }
}

/// Writes algorithm outputs as [`Outputs`] describes them, `name=value`
/// (the value as [`write_derived`] writes it) for each, separated by
/// `, `: for outputs named at run time, such as Python's.
///
/// # Arguments
///
/// * `outputs` - Each output's name and value.
/// * `f`       - Where they are written.
///
/// # Returns
///
/// `Ok(())` once they are written.
///
/// # Errors
///
/// Fails if `f` does.
pub fn write_outputs<'a, 'b, W: fmt::Write + ?Sized>(
    outputs: impl IntoIterator<Item = (&'a str, Derived<'b>)>,
    f: &mut W,
) -> fmt::Result {
    write_joined(outputs, f, |f, (name, value)| {
        write!(f, "{name}=")?;
        write_derived(value, f)
    })
}

/// Whether `x` lies in an alarm range; a bound of `None` is infinite.
pub fn in_band<T: PartialOrd>(
    x: T,
    lo: Option<T>,
    lo_incl: bool,
    hi: Option<T>,
    hi_incl: bool,
) -> bool {
    lo.is_none_or(|lo| if lo_incl { x >= lo } else { x > lo })
        && hi.is_none_or(|hi| if hi_incl { x <= hi } else { x < hi })
}

/// Finds the alarm level of an enumeration value.
///
/// # Arguments
///
/// * `x`       - The value: an `i64`, or the wider integer that an
///               enumeration with an integer encoding of more than 64 bits
///               holds.
/// * `labels`  - (first value, last value, level) ranges, in order.
/// * `default` - The level when no range holds `x`.
///
/// # Returns
///
/// The level of the first range holding `x`, else `default`.
pub fn enum_alarm<T: PartialOrd + Copy>(
    x: T,
    labels: &[(T, T, u8)],
    default: u8,
) -> u8 {
    labels
        .iter()
        .find(|&&(lo, hi, _)| lo <= x && x <= hi)
        .map_or(default, |l| l.2)
}

/// An automaton over UTF-8 bytes that a string alarm's pattern compiles to:
/// state `q`'s transitions are `trans[starts[q]..starts[q + 1]]`, each
/// (first byte, last byte, next state).
pub struct Dfa {
    pub starts: &'static [u16],
    pub trans: &'static [(u8, u8, u16)],
    pub accept: &'static [bool],
}

/// Runs an automaton over bytes.
///
/// # Arguments
///
/// * `dfa`  - The automaton; it starts in state 0.
/// * `data` - The bytes.
///
/// # Returns
///
/// Whether `dfa` accepts all of `data`.
pub fn dfa_match(dfa: &Dfa, data: &[u8]) -> bool {
    dfa_accepts(dfa.starts, dfa.trans, dfa.accept, data)
}

/// Runs an automaton, given by its parts, over bytes, as [`dfa_match`]
/// runs a [`Dfa`]: for automata made at run time, such as Python's.
///
/// # Arguments
///
/// * `starts` - Where each state's transitions start in `trans`, and
///              where the last state's end.
/// * `trans`  - Each transition: the lowest and highest byte it takes,
///              and the state it goes to, as a tuple or as anything that
///              gives one, such as the C library's `xtce_pk_dfa_trans`.
/// * `accept` - Whether each state accepts.
/// * `data`   - The bytes.
///
/// # Returns
///
/// Whether the automaton accepts `data`; false if it is malformed.
pub fn dfa_accepts<T: Copy + Into<(u8, u8, u16)>>(
    starts: &[u16],
    trans: &[T],
    accept: &[bool],
    data: &[u8],
) -> bool {
    let mut q = 0usize;
    for &b in data {
        let (Some(&a), Some(&z)) = (starts.get(q), starts.get(q + 1)) else {
            return false;
        };
        let Some(row) = trans.get(a as usize..z as usize) else {
            return false;
        };
        let found = row
            .iter()
            .map(|&t| t.into())
            .find(|&(lo, hi, _)| lo <= b && b <= hi);
        match found {
            Some((_, _, next)) => q = next as usize,
            None => return false,
        }
    }
    accept.get(q).copied().unwrap_or(false)
}

/// Finds the alarm level of a string.
///
/// # Arguments
///
/// * `s`        - The string.
/// * `patterns` - (automaton, level) pairs, in order.
/// * `default`  - The level when no automaton matches `s`.
///
/// # Returns
///
/// The level of the first automaton that accepts all of `s`, else
/// `default`.
pub fn pattern_alarm(s: &str, patterns: &[(&Dfa, u8)], default: u8) -> u8 {
    patterns
        .iter()
        .find(|(d, _)| dfa_match(d, s.as_bytes()))
        .map_or(default, |p| p.1)
}

pub fn describe_f64<W: fmt::Write + ?Sized>(
    x: f64,
    out: &mut W,
) -> fmt::Result {
    write_double(x, out)
}

/// Writes a string as every runtime's `describe` does: in double quotes,
/// with `"` and backslash escaped by a backslash and control characters as
/// `\xNN`.
///
/// # Arguments
///
/// * `s`   - The string.
/// * `out` - Where to write it.
///
/// # Returns
///
/// `Ok(())` once the text is written.
///
/// # Errors
///
/// Any error from `out`.
pub fn describe_str<W: fmt::Write + ?Sized>(
    s: &str,
    out: &mut W,
) -> fmt::Result {
    out.write_char('"')?;
    for c in s.chars() {
        match c {
            '"' => out.write_str("\\\"")?,
            '\\' => out.write_str("\\\\")?,
            c if (c as u32) < 0x20 || c as u32 == 0x7f => {
                write!(out, "\\x{:02x}", c as u32)?
            }
            c => out.write_char(c)?,
        }
    }
    out.write_char('"')
}

/// Text for an optional field that is absent.
pub const DESCRIBE_NONE: &str = "none";

/// Writes bytes as every runtime's `describe` does: `0x` then two lower
/// case hex digits a byte.
///
/// # Arguments
///
/// * `b`   - The bytes.
/// * `out` - Where to write them.
///
/// # Returns
///
/// `Ok(())` once the text is written.
///
/// # Errors
///
/// Any error from `out`.
pub fn describe_bytes<W: fmt::Write + ?Sized>(
    b: &[u8],
    out: &mut W,
) -> fmt::Result {
    out.write_str("0x")?;
    for x in b {
        write!(out, "{x:02x}")?;
    }
    Ok(())
}

/// The most bytes of a value's canonical text that a
/// [`PacketError::Changed`] keeps of the value a packet holds: the text is
/// cut there, at the start of a character, and `...` marks the cut.
pub const FOUND_MAX: usize = 44;

/// What marks the end of a [`Found`] whose text was cut.
const FOUND_CUT: &str = "...";

/// The room a [`Found`] has: [`FOUND_MAX`] bytes of text and the mark of a
/// cut, `...`, after them.
pub const FOUND_ROOM: usize = FOUND_MAX + FOUND_CUT.len();

/// The start of a value's canonical text, as an error holds it without
/// allocating: at most [`FOUND_MAX`] bytes of the text, then `...` where
/// the text goes on past them.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Found {
    /// The text, the mark of a cut included; the bytes past `len` are
    /// zero.
    bytes: [u8; FOUND_ROOM],
    /// How many of `bytes` the text takes.
    len: u8,
}

impl Found {
    /// No text, as a `Changed` made from its kind alone holds.
    pub const EMPTY: Found = Found {
        bytes: [0; FOUND_ROOM],
        len: 0,
    };

    /// Keeps the start of a text, cutting it as [`FOUND_MAX`] says.
    ///
    /// # Arguments
    ///
    /// * `text` - The text.
    ///
    /// # Returns
    ///
    /// The text kept.
    pub fn new(text: &str) -> Self {
        let mut keep = text.len().min(FOUND_MAX);
        while !text.is_char_boundary(keep) {
            keep -= 1;
        }
        Self::of(&text[..keep], keep < text.len())
    }

    /// Keeps a text as another runtime's [`Found`] showed it, such as the
    /// C interface's copy: whole if it fits, which it does, else as
    /// [`Found::new`] keeps it.
    ///
    /// # Arguments
    ///
    /// * `shown` - The text, as [`Found::as_str`] gave it.
    ///
    /// # Returns
    ///
    /// The text kept.
    pub fn shown(shown: &str) -> Self {
        if shown.len() > FOUND_ROOM {
            return Self::new(shown);
        }
        let mut f = Self::EMPTY;
        f.bytes[..shown.len()].copy_from_slice(shown.as_bytes());
        f.len = shown.len() as u8;
        f
    }

    /// Makes one from the start of a text already cut.
    ///
    /// # Arguments
    ///
    /// * `kept` - The start kept, at most [`FOUND_MAX`] bytes.
    /// * `cut`  - Whether the text goes on past it.
    ///
    /// # Returns
    ///
    /// The text kept, with the mark of a cut where it was cut.
    fn of(kept: &str, cut: bool) -> Self {
        let mut f = Self::EMPTY;
        let n = kept.len().min(FOUND_MAX);
        f.bytes[..n].copy_from_slice(&kept.as_bytes()[..n]);
        let mut len = n;
        if cut {
            f.bytes[len..len + FOUND_CUT.len()]
                .copy_from_slice(FOUND_CUT.as_bytes());
            len += FOUND_CUT.len();
        }
        f.len = len as u8;
        f
    }

    /// Gives the text kept.
    ///
    /// # Returns
    ///
    /// The text, with `...` at its end where it was cut.
    pub fn as_str(&self) -> &str {
        // Only whole characters of a str, and the ASCII mark of a cut,
        // are ever kept, so the bytes are always UTF-8.
        core::str::from_utf8(&self.bytes[..self.len as usize]).unwrap_or("")
    }
}

impl fmt::Debug for Found {
    /// Writes the text kept, quoted, as a str's Debug does.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.as_str(), f)
    }
}

impl fmt::Display for Found {
    /// Writes the text kept.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Compares a value's canonical text, as it is written, with the text a
/// value must have, without allocating, and keeps the start of what is
/// written for an error, as [`Found`] keeps it. Decoding a constant
/// parameter checks its value so (undefined 176).
pub struct SameText<'a> {
    /// The text the value must have.
    expected: &'a [u8],
    /// How many bytes have been written.
    written: usize,
    /// Whether every byte written so far is the expected text's at the
    /// same place.
    same: bool,
    /// The start of what has been written.
    kept: [u8; FOUND_MAX],
    /// How many bytes of `kept` hold it.
    kept_len: usize,
    /// Whether more has been written than `kept` holds.
    cut: bool,
}

impl<'a> SameText<'a> {
    /// Makes a comparison with a text, nothing written yet.
    ///
    /// # Arguments
    ///
    /// * `expected` - The text the value must have.
    ///
    /// # Returns
    ///
    /// The comparison.
    pub fn new(expected: &'a str) -> Self {
        SameText {
            expected: expected.as_bytes(),
            written: 0,
            same: true,
            kept: [0; FOUND_MAX],
            kept_len: 0,
            cut: false,
        }
    }

    /// Notes that the text goes on past what has been written, where the
    /// writer couldn't hold the rest: it then differs from the expected
    /// text, and the start kept is marked cut.
    pub fn goes_on(&mut self) {
        self.same = false;
        self.cut = true;
    }

    /// Says whether what has been written differs from the expected text.
    ///
    /// # Returns
    ///
    /// `None` if it is the expected text, else the start of what was
    /// written.
    pub fn changed(&self) -> Option<Found> {
        if self.same && self.written == self.expected.len() {
            return None;
        }
        // Only whole characters are kept.
        let kept =
            core::str::from_utf8(&self.kept[..self.kept_len]).unwrap_or("");
        Some(Found::of(kept, self.cut))
    }
}

impl fmt::Write for SameText<'_> {
    /// Compares the text with the expected text's at the place it is
    /// written, and keeps it while there is room.
    ///
    /// # Arguments
    ///
    /// * `s` - The text written.
    ///
    /// # Returns
    ///
    /// `Ok(())`: writing never fails.
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let end = self.written + s.len();
        self.same = self.same
            && self.expected.get(self.written..end) == Some(s.as_bytes());
        self.written = end;
        if !self.cut {
            let mut keep = s.len().min(FOUND_MAX - self.kept_len);
            while !s.is_char_boundary(keep) {
                keep -= 1;
            }
            let at = self.kept_len;
            self.kept[at..at + keep].copy_from_slice(&s.as_bytes()[..keep]);
            self.kept_len += keep;
            self.cut = keep < s.len();
        }
        Ok(())
    }
}

/// Checks, when decoding, that the value a packet holds of a parameter
/// whose ParameterProperties give dataSource `constant` is its current
/// value, its initialValue, by their canonical texts, as code generated
/// with `--resolve-open constant-changed:runtime-error` does (undefined
/// 176).
///
/// # Arguments
///
/// * `field`    - The parameter's field.
/// * `expected` - The canonical text of its initialValue.
/// * `describe` - Writes the canonical text of the packet's value.
///
/// # Returns
///
/// `Ok(())` if the texts are the same.
///
/// # Errors
///
/// `Changed`, holding the start of the packet's value's text, if they
/// differ.
pub fn check_constant<F>(
    field: &'static str,
    expected: &'static str,
    describe: F,
) -> Result<()>
where
    F: FnOnce(&mut SameText<'static>) -> fmt::Result,
{
    let mut t = SameText::new(expected);
    // Writing to a SameText never fails, and a value's canonical text is
    // only ever written to one: what was written is compared.
    let _ = describe(&mut t);
    match t.changed() {
        None => Ok(()),
        Some(found) => Err(PacketError::Changed {
            field,
            expected,
            found,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Compares a text with an expected one, as written in pieces.
    ///
    /// # Arguments
    ///
    /// * `expected` - The expected text.
    /// * `pieces`   - The text, in the pieces it is written in.
    ///
    /// # Returns
    ///
    /// What [`SameText::changed`] gives, as text.
    fn compared(expected: &str, pieces: &[&str]) -> Option<String> {
        let mut t = SameText::new(expected);
        for p in pieces {
            fmt::Write::write_str(&mut t, p).unwrap();
        }
        t.changed().map(|f| f.as_str().to_string())
    }

    #[test]
    fn same_text_is_the_same_however_it_is_written() {
        assert_eq!(compared("abc", &["abc"]), None);
        assert_eq!(compared("abc", &["a", "", "bc"]), None);
        assert_eq!(compared("", &[]), None);
    }

    #[test]
    fn same_text_differs_in_a_byte_or_a_length() {
        assert_eq!(compared("abc", &["abd"]).as_deref(), Some("abd"));
        // A start of the expected text, and one that goes on past it.
        assert_eq!(compared("abc", &["ab"]).as_deref(), Some("ab"));
        assert_eq!(compared("abc", &["abc", "d"]).as_deref(), Some("abcd"));
        assert_eq!(compared("abc", &[]).as_deref(), Some(""));
    }

    #[test]
    fn same_text_keeps_whole_characters_up_to_found_max() {
        let long = "x".repeat(FOUND_MAX + 5);
        let want = format!("{}...", "x".repeat(FOUND_MAX));
        assert_eq!(compared("", &[&long]), Some(want.clone()));
        // Cut in pieces, as described values are written.
        let pieces: Vec<&str> = (0..FOUND_MAX + 5).map(|_| "x").collect();
        assert_eq!(compared("", &pieces), Some(want));
        // A two-byte character that would end past the limit isn't kept.
        let text = format!("{}é", "x".repeat(FOUND_MAX - 1));
        let want = format!("{}...", "x".repeat(FOUND_MAX - 1));
        assert_eq!(compared("", &[&text]), Some(want));
    }

    #[test]
    fn same_text_that_goes_on_differs_and_is_cut() {
        let mut t = SameText::new("abc");
        fmt::Write::write_str(&mut t, "abc").unwrap();
        t.goes_on();
        assert_eq!(t.changed().map(|f| f.to_string()), Some("abc...".into()));
    }

    #[test]
    fn found_keeps_a_shown_text_whole() {
        let shown = format!("{}...", "y".repeat(FOUND_MAX));
        assert_eq!(Found::shown(&shown).as_str(), shown);
        assert_eq!(Found::new("short").as_str(), "short");
        assert_eq!(Found::EMPTY.as_str(), "");
    }

    #[test]
    fn check_constant_fails_with_changed_naming_both_values() {
        let seven = |f: &mut SameText<'static>| fmt::Write::write_str(f, "7");
        let five = |f: &mut SameText<'static>| fmt::Write::write_str(f, "5");
        assert_eq!(check_constant("K", "5", five), Ok(()));
        let e = check_constant("K", "5", seven).unwrap_err();
        assert_eq!(e.kind(), "Changed");
        assert_eq!(e.names(), ("K", "5"));
        assert_eq!(e.found(), "7");
        let text = e.to_string();
        assert!(text.starts_with("the packet holds 7 for K, but K is"));
        assert!(text.contains("initialValue, is 5:"), "{text}");
        assert!(text.contains("(undefined 176)"), "{text}");
    }

    #[test]
    fn a_changed_without_the_value_found_says_another_value() {
        let e = PacketError::from_kind("Changed", "K", "5").unwrap();
        assert_eq!(e.found(), "");
        let text = e.to_string();
        assert!(
            text.starts_with("the packet holds another value for K, but"),
            "{text}"
        );
    }

    /// The CRC-16/CCITT-FALSE of bytes, computed bit by bit here rather
    /// than by the runtime, to check it.
    ///
    /// # Arguments
    ///
    /// * `bytes` - The bytes.
    ///
    /// # Returns
    ///
    /// The CRC.
    fn ccitt(bytes: &[u8]) -> u64 {
        let mut reg = 0xffffu16;
        for &b in bytes {
            reg ^= u16::from(b) << 8;
            for _ in 0..8 {
                reg = if reg & 0x8000 != 0 {
                    (reg << 1) ^ 0x1021
                } else {
                    reg << 1
                };
            }
        }
        u64::from(reg)
    }

    #[test]
    fn a_crc_swaps_or_reflects_its_remainder() {
        // CRC-32 of "123456789", its remainder reflected (the usual
        // CRC-32), its bytes swapped, or both; each worked out apart from
        // this code.
        let crc = |reflect_remainder, swap_remainder| Checksum::Crc {
            width: 32,
            poly: 0x04c1_1db7,
            init: 0xffff_ffff,
            final_xor: 0xffff_ffff,
            reflect_data: true,
            reflect_remainder,
            swap_remainder,
            little_endian: None,
        };
        let data = b"123456789";
        let sum = |c: Checksum| checksum(&c, data, 0, 72, "f");
        assert_eq!(sum(crc(true, false)), Ok(0xcbf4_3926));
        assert_eq!(sum(crc(false, true)), Ok(0xd32f_9c64));
        assert_eq!(sum(crc(true, true)), Ok(0xd9c6_0b34 ^ 0xffff_ffff));
        // A 16-bit swap, before a FinalXOR whose bytes differ.
        let c16 = Checksum::Crc {
            width: 16,
            poly: 0x1021,
            init: 0xffff,
            final_xor: 0x00ff,
            reflect_data: false,
            reflect_remainder: false,
            swap_remainder: true,
            little_endian: None,
        };
        assert_eq!(checksum(&c16, data, 0, 72, "f"), Ok(0xb129 ^ 0x00ff));
        // A remainder that isn't whole bytes has none to swap.
        let c12 = Checksum::Crc {
            width: 12,
            poly: 0x80f,
            init: 0,
            final_xor: 0,
            reflect_data: false,
            reflect_remainder: false,
            swap_remainder: true,
            little_endian: None,
        };
        assert_eq!(
            checksum(&c12, data, 0, 72, "f"),
            Err(PacketError::InvalidValue { field: "f" })
        );
    }

    #[test]
    fn a_crc_takes_little_endian_data() {
        // Incomplete 23: each CRC worked out apart from this code, by
        // polynomial division of the bytes as each reading orders them.
        let crc = |width, poly, init, reflect_data, word, tail| Checksum::Crc {
            width,
            poly,
            init,
            final_xor: 0,
            reflect_data,
            reflect_remainder: false,
            swap_remainder: false,
            little_endian: Some(LittleEndian { word, tail }),
        };
        let c16 =
            |reflect, word, tail| crc(16, 0x1021, 0xffff, reflect, word, tail);
        let c8 = |word, tail| crc(8, 0x07, 0, false, word, tail);
        use DataTail::{Leave, PadBack, PadFront, Reject};
        use DataWord::{CrcWidth, WholeData};
        let sum =
            |c: Checksum, data: &[u8], bits| checksum(&c, data, 0, bits, "f");
        // "1234": 2-byte words give 2143, the whole data 4321.
        assert_eq!(sum(c16(false, CrcWidth, Reject), b"1234", 32), Ok(0x78b5));
        assert_eq!(sum(c16(false, WholeData, Reject), b"1234", 32), Ok(0xbba8));
        // "123": a word, 21, and a byte left over, 3, which pad-front
        // makes 21 3 00, pad-back 21 00 3, and leave 21 3.
        let odd = |tail| sum(c16(false, CrcWidth, tail), b"123", 24);
        let part = |bits, word| {
            Err(PacketError::PartWord {
                field: "f",
                bits,
                word,
            })
        };
        assert_eq!(odd(Reject), part(24, 16));
        let e = odd(Reject).unwrap_err().to_string();
        assert!(e.starts_with("the CRC in f takes its data in"), "{e}");
        assert!(e.contains("is 24 bits long, not a whole number of 16-bit"));
        assert!(e.contains("--resolve-open data-reflect-tail:pad-front"));
        assert_eq!(odd(PadFront), Ok(0xe712));
        assert_eq!(odd(PadBack), Ok(0xb1e4));
        assert_eq!(odd(Leave), Ok(0x57cd));
        // As one word, it is whole bytes: 321.
        assert_eq!(sum(c16(false, WholeData, Reject), b"123", 24), Ok(0x15ec));
        // "1" and the 4 bits 0101. In 8-bit words, pad-front makes 31 05,
        // pad-back 31 50, and leave 31 0101; as one word of 16 bits,
        // pad-front makes 0315, given as 15 03, pad-back 3150, given as
        // 50 31, and leave takes them as they come.
        let bits = [0x31, 0x50];
        let b = |word, tail| sum(c8(word, tail), &bits, 12);
        assert_eq!(b(CrcWidth, Reject), part(12, 8));
        assert_eq!(b(CrcWidth, PadFront), Ok(0xf7));
        assert_eq!(b(CrcWidth, PadBack), Ok(0x5b));
        assert_eq!(b(CrcWidth, Leave), Ok(0x54));
        // As one word, the data must be whole bytes.
        assert_eq!(b(WholeData, Reject), part(12, 8));
        assert_eq!(b(WholeData, PadFront), Ok(0x1f));
        assert_eq!(b(WholeData, PadBack), Ok(0x9b));
        assert_eq!(b(WholeData, Leave), Ok(0x54));
        // With reflect_data, the bits of each byte are reflected after the
        // bytes are put in order: "12" as 21, then 4C 8C.
        assert_eq!(sum(c16(true, CrcWidth, Reject), b"12", 16), Ok(0x05aa));
        // A width that isn't whole bytes has no byte order.
        let c12 = crc(12, 0x80f, 0, false, CrcWidth, Leave);
        assert_eq!(
            checksum(&c12, b"123", 0, 24, "f"),
            Err(PacketError::InvalidValue { field: "f" })
        );
        // No data is no words.
        assert_eq!(sum(c16(false, WholeData, Reject), b"", 0), Ok(0xffff));
        // The names are the readings'.
        for w in DataWord::ALL {
            assert_eq!(DataWord::from_name(w.name()), Some(w));
        }
        for t in DataTail::ALL {
            assert_eq!(DataTail::from_name(t.name()), Some(t));
        }
        assert_eq!(DataTail::from_name("pad"), None);
    }

    #[test]
    fn a_hole_leaves_its_bits_out() {
        let crc = Checksum::Crc {
            width: 16,
            poly: 0x1021,
            init: 0xffff,
            final_xor: 0,
            reflect_data: false,
            reflect_remainder: false,
            swap_remainder: false,
            little_endian: None,
        };
        // "123456789", with a 16-bit field of junk after the 3.
        let data = b"123\xAB\xCD456789";
        let want = ccitt(b"123456789");
        assert_eq!(want, 0x29b1);
        let got = checksum_skip(&crc, data, 0, 88, 24, 16, "f");
        assert_eq!(got, Ok(want));
        // A hole past the end, or of no bits, leaves nothing out.
        let plain = &data[..3];
        let three = ccitt(plain);
        assert_eq!(checksum_skip(&crc, data, 0, 24, 24, 16, "f"), Ok(three));
        assert_eq!(checksum_skip(&crc, plain, 0, 24, 8, 0, "f"), Ok(three));
        // One starting before the range is cut to it.
        assert_eq!(
            checksum_skip(&crc, data, 24, 88, 16, 24, "f"),
            Ok(ccitt(&data[5..]))
        );
        // A hole that isn't whole bytes: the words run across it.
        let sum = Checksum::Sum(8);
        let odd = [0x0f, 0xf0, 0xff];
        assert_eq!(checksum_skip(&sum, &odd, 0, 24, 4, 8, "f"), Ok(0xff));
        // Digits are counted without the hole.
        let luhn = [0x79, 0x92, 0x73, 0x98, 0xf7, 0x10];
        let five = [0x79, 0x92, 0x73, 0x98, 0x71];
        assert_eq!(
            checksum_skip(&Checksum::Luhn, &luhn, 0, 44, 32, 4, "f"),
            checksum(&Checksum::Luhn, &five, 0, 40, "f")
        );
        // A custom checksum can't be given a hole.
        let custom = Checksum::Custom(|_, _, _| Some(0), "Zero");
        assert_eq!(
            checksum_skip(&custom, &odd, 0, 24, 4, 8, "f"),
            Err(PacketError::NoAlgorithm { name: "f" })
        );
        assert_eq!(checksum(&custom, &odd, 0, 24, "f"), Ok(0));
        // One whose function can't compute it is an error naming the
        // field and the algorithm, never a checksum of 0.
        let fails = Checksum::Custom(|_, _, _| None, "Fails");
        let e = checksum(&fails, &odd, 0, 24, "f").unwrap_err();
        assert_eq!(
            e,
            PacketError::ChecksumFailed {
                field: "f",
                algorithm: "Fails"
            }
        );
        let text = e.to_string();
        assert!(text.contains("checksum in f"), "{text}");
        assert!(text.contains("algorithm Fails"), "{text}");
    }

    /// Computes a checksum over whole bytes.
    ///
    /// # Arguments
    ///
    /// * `c`    - The checksum.
    /// * `data` - The bytes.
    ///
    /// # Returns
    ///
    /// What [`checksum`] gives.
    fn over(c: Checksum, data: &[u8]) -> Result<u64> {
        checksum(&c, data, 0, 8 * data.len(), "f")
    }

    #[test]
    fn checksum_readings_give_published_values() {
        // RFC 1071's example, section 3: the octets 00 01 f2 03 f4 f5 f6
        // f7 sum to ddf2, and the checksum is its complement. An odd octet
        // is padded: 0102 + 0300 = 0402, complemented fbfd.
        let rfc1071 = [0x00, 0x01, 0xf2, 0x03, 0xf4, 0xf5, 0xf6, 0xf7];
        assert_eq!(over(Checksum::SumOnes(16), &rfc1071), Ok(0x220d));
        assert_eq!(over(Checksum::SumOnes(16), &[1, 2, 3]), Ok(0xfbfd));
        // GNU sum -r and sum -s of "123456789" print 53615 and 477.
        let nine = b"123456789";
        assert_eq!(over(Checksum::UnixSum, nine), Ok(53615));
        assert_eq!(over(Checksum::UnixSumSysv, nine), Ok(477));
        // RFC 1146's 8-bit Fletcher of "abcde": A = 495 in ones'
        // complement, f0, and B = c8; A first. RFC 1146 gives no check
        // values: these are its loop worked by hand, and agree with the
        // published Fletcher-16 values (c8f0, 2057, 0627) with the two
        // sums the other way round.
        for (s, v) in [
            (&b"abcde"[..], 0xf0c8),
            (b"abcdef", 0x5720),
            (b"abcdefgh", 0x2706),
        ] {
            assert_eq!(over(Checksum::FletcherAFirst(16), s), Ok(v));
        }
        // Ones' complement keeps ff where a modulus of 255 gives 0.
        assert_eq!(over(Checksum::FletcherAFirst(16), &[0xff]), Ok(0xffff));
        assert_eq!(over(Checksum::Fletcher(16), &[0xff]), Ok(0));
        // The 16-bit algorithm: words 6162 6364 6500, the odd octet padded.
        assert_eq!(
            over(Checksum::FletcherAFirst(32), b"abcde"),
            Ok(0x29c7_4ff0)
        );
        assert_eq!(
            over(Checksum::FletcherAFirst(32), &[0xff]),
            Ok(0xff00_ff00)
        );
        // The published Fletcher-16 values, B above A, and Fletcher-32 of
        // little-endian words, as the fletcher crate's tests give them.
        for (s, v16, v32) in [
            (&b"abcde"[..], 0xc8f0, 0xf04f_c729),
            (b"abcdef", 0x2057, 0x5650_2d2a),
            (b"abcdefgh", 0x0627, 0xebe1_9591),
        ] {
            assert_eq!(over(Checksum::Fletcher(16), s), Ok(v16));
            assert_eq!(over(Checksum::FletcherLe(16), s), Ok(v16));
            assert_eq!(over(Checksum::FletcherLe(32), s), Ok(v32));
        }
        assert_eq!(over(Checksum::Fletcher(32), b"abcdef"), Ok(0x5056_2a2d));
        // Bits that aren't whole octets are refused.
        for c in [
            Checksum::SumOnes(16),
            Checksum::UnixSum,
            Checksum::UnixSumSysv,
            Checksum::FletcherAFirst(16),
            Checksum::FletcherAFirst(32),
            Checksum::Fletcher(16),
            Checksum::FletcherLe(32),
            Checksum::Adler32,
        ] {
            assert_eq!(
                checksum(&c, &[1, 2, 3], 0, 20, "f"),
                Err(PacketError::BadSize { field: "f" }),
                "{c:?}"
            );
        }
    }

    #[test]
    fn every_kind_makes_an_error_of_that_kind() {
        for k in PacketError::KINDS {
            let e = PacketError::from_kind(k, "a", "b").expect(k);
            assert_eq!(e.kind(), k);
        }
        assert_eq!(PacketError::from_kind("Nothing", "a", "b"), None);
    }

    #[test]
    fn outputs_take_their_types() {
        use Rounding::*;
        let fail = |e| Derived::Failed(e);
        assert_eq!(derive_int(None, 0.0, 255.0, Trunc), Derived::Absent);
        assert_eq!(derive_int(Some(2.7), 0.0, 255.0, Trunc), Derived::Int(2));
        assert_eq!(
            derive_int(Some(2.5), 0.0, 255.0, HalfAway),
            Derived::Int(3)
        );
        assert_eq!(
            derive_int(Some(-2.5), -128.0, 127.0, HalfAway),
            Derived::Int(-3)
        );
        assert_eq!(
            derive_int(Some(255.4), 0.0, 255.0, Trunc),
            Derived::Int(255)
        );
        let out = fail(OutputError::OutOfRange);
        assert_eq!(derive_int(Some(256.0), 0.0, 255.0, Trunc), out);
        assert_eq!(derive_int(Some(-1.0), 0.0, 255.0, Trunc), out);
        assert_eq!(derive_int(Some(f64::NAN), 0.0, 255.0, Trunc), out);
        let labels = [(0, 0, "OFF"), (1, 3, "ON"), (1, 1, "LATER")];
        assert_eq!(derive_enum(None, Trunc, labels), Derived::Absent);
        assert_eq!(
            derive_enum(Some(2.9), Trunc, labels),
            Derived::Enum(2, "ON")
        );
        assert_eq!(
            derive_enum(Some(0.5), HalfAway, labels),
            Derived::Enum(1, "ON")
        );
        let none = fail(OutputError::InvalidValue);
        assert_eq!(derive_enum(Some(4.0), Trunc, labels), none);
        assert_eq!(derive_enum(Some(1e300), Trunc, labels), none);
        assert_eq!(derive_enum(Some(f64::NAN), Trunc, labels), none);
        assert_eq!(derive_bool(None), Derived::Absent);
        assert_eq!(derive_bool(Some(0.0)), Derived::Bool(false));
        assert_eq!(derive_bool(Some(-0.0)), Derived::Bool(false));
        assert_eq!(derive_bool(Some(0.25)), Derived::Bool(true));
        assert_eq!(derive_bool(Some(f64::INFINITY)), Derived::Bool(true));
        assert_eq!(derive_bool(Some(f64::NAN)), none);
        assert!(Derived::Float(1.0).present());
        assert!(!out.present() && !Derived::Absent.present());
        let mut o = Outputs::<3>::new();
        o.push("a", Derived::Int(7));
        o.push("b", Derived::Bool(false));
        o.push("c", none);
        assert_eq!(o.to_string(), "a=7, b=false, c=error(InvalidValue)");
    }

    #[test]
    fn output_errors_are_found_by_their_kinds() {
        for e in OutputError::ALL {
            assert_eq!(OutputError::from_kind(e.kind()), Some(e));
        }
        assert_eq!(OutputError::from_kind("Truncated"), None);
    }

    #[test]
    fn undefined_operations() {
        // Undefined 47: what the schema calls undefined, and what IEEE 754
        // signals as an invalid operation or a division by zero.
        use undefined_operation as u;
        use MathOperator::*;
        let inf = f64::INFINITY;
        let cases = [
            (Div, 1.0, 0.0, Some(u::DIV_ZERO)),
            (Div, 0.0, 0.0, Some(u::DIV_ZERO)),
            (Div, inf, inf, Some(u::DIV_INFINITE)),
            (Div, 1.0, 4.0, None),
            (Mod, 7.0, 0.0, Some(u::MOD_ZERO)),
            (Rem, inf, 2.0, Some(u::MOD_INFINITE)),
            (Mod, 7.0, -3.0, None),
            (EuclidDiv, 7.0, 0.0, Some(u::EUCLID_ZERO)),
            (EuclidDiv, inf, 2.0, Some(u::EUCLID_INFINITE)),
            (Pow, -8.0, 0.5, Some(u::POW_IMAGINARY)),
            (Pow, 0.0, -1.0, Some(u::POW_ZERO)),
            (Pow, -8.0, 3.0, None),
            (RevPow, -1.0, 0.0, Some(u::POW_ZERO)),
            (RevPow, 0.5, -8.0, Some(u::POW_IMAGINARY)),
            (Ln, 0.0, 0.0, Some(u::LN_DOMAIN)),
            (Ln, -1.0, 0.0, Some(u::LN_DOMAIN)),
            (Log10, 0.0, 0.0, Some(u::LOG_DOMAIN)),
            (Log10, 10.0, 0.0, None),
            (Inv, 0.0, 0.0, Some(u::INV_ZERO)),
            (Inv, -2.0, 0.0, Some(u::INV_NEGATIVE)),
            (Inv, 2.0, 0.0, None),
            (Factorial, -1.0, 0.0, Some(u::FACTORIAL_DOMAIN)),
            (Factorial, 2.5, 0.0, Some(u::FACTORIAL_DOMAIN)),
            (Factorial, 171.0, 0.0, None),
            (Atan2, 0.0, 0.0, Some(u::ATAN2_ZEROS)),
            (Atan2, 0.0, 1.0, None),
            (Atanh, 1.0, 0.0, Some(u::ATANH_DOMAIN)),
            (Atanh, -2.0, 0.0, Some(u::ATANH_DOMAIN)),
            (Atanh, 0.5, 0.0, None),
            (Acosh, 0.5, 0.0, Some(u::ACOSH_DOMAIN)),
            (Acos, 2.0, 0.0, Some(u::ARC_DOMAIN)),
            (Asin, -2.0, 0.0, Some(u::ARC_DOMAIN)),
            (Sin, inf, 0.0, Some(u::TRIG_INFINITE)),
            (Tan, 1.0, 0.0, None),
            (Add, inf, -inf, Some(u::ADD_INFINITIES)),
            (Sub, inf, inf, Some(u::SUB_INFINITIES)),
            (Mul, 0.0, inf, Some(u::MUL_ZERO_INFINITE)),
            (Mul, 1e300, 1e300, None),
            (Exp, 1000.0, 0.0, None),
            (BitAnd, 1e30, 1.0, Some(u::BITWISE_RANGE)),
            (Shl, 1.0, 64.0, Some(u::BITWISE_RANGE)),
            (Shr, 8.0, -1.0, Some(u::BITWISE_RANGE)),
            (Shl, 1.0, 63.0, None),
            // An operand that is already NaN isn't counted.
            (Div, f64::NAN, 0.0, None),
            (Ln, f64::NAN, 0.0, None),
        ];
        for (op, a, b, want) in cases {
            let r = math(op, a, b);
            assert_eq!(undefined(op, a, b, r), want, "{op:?} {a} {b}");
            let got = math_defined(op, a, b, "f");
            match want {
                Some(operation) => assert_eq!(
                    got,
                    Err(PacketError::Undefined {
                        field: "f",
                        operation
                    })
                ),
                None => {
                    assert_eq!(got.map(f64::to_bits), Ok(r.to_bits()), "{op:?}")
                }
            }
        }
        let e = PacketError::Undefined {
            field: "Q",
            operation: u::DIV_ZERO,
        };
        let text = e.to_string();
        assert!(text.starts_with("Q has no value"), "{text}");
        assert!(text.contains(u::DIV_ZERO), "{text}");
        assert!(text.contains("undefined-arithmetic:float-result"), "{text}");
        assert_eq!(UNDEFINED_OPERATIONS.len(), UNDEFINED_OPERATIONS_NUL.len());
        for (t, n) in UNDEFINED_OPERATIONS.iter().zip(UNDEFINED_OPERATIONS_NUL)
        {
            assert_eq!(format!("{t}\0"), *n);
        }
        // An output fails with Undefined, and so does one whose
        // calibrator has an operation that is.
        let undefined = Derived::Failed(OutputError::Undefined);
        assert_eq!(derive_defined(Err(e.clone()), Derived::float), undefined);
        assert_eq!(
            derive_defined(Ok(Some(2.0)), Derived::float),
            Derived::Float(2.0)
        );
        let fails = |_: f64| -> Result<f64> { Err(e.clone()) };
        assert_eq!(
            derive_calibrated(Some(1.0), fails, Derived::float),
            undefined
        );
        assert_eq!(undefined.to_string(), "error(Undefined)");
    }

    #[test]
    fn calibrated_outputs() {
        // Undefined 100, under algorithm-output-value:raw.
        let twice = |x: f64| -> Result<f64> { Ok(2.0 * x) };
        let refuse = |_: f64| -> Result<f64> {
            Err(PacketError::Calibration { field: "o" })
        };
        let int = |y| derive_int(y, 0.0, 255.0, Rounding::Trunc);
        assert_eq!(derive_calibrated(Some(2.75), twice, int), Derived::Int(5));
        assert_eq!(derive_calibrated(None, twice, int), Derived::Absent);
        assert_eq!(
            derive_calibrated(Some(2.0), refuse, Derived::float),
            Derived::Failed(OutputError::Calibration)
        );
        let o = Derived::Failed(OutputError::Calibration);
        assert_eq!(o.to_string(), "error(Calibration)");
    }

    #[test]
    fn rounding_modes() {
        use Rounding::*;
        let cases = [
            (2.5, HalfAway, 3.0),
            (-2.5, HalfAway, -3.0),
            (-0.5, HalfAway, -1.0),
            (2.5, HalfUp, 3.0),
            (-2.5, HalfUp, -2.0),
            (-0.5, HalfUp, 0.0),
            (0.5, HalfUp, 1.0),
            (2.7, Trunc, 2.0),
            (-2.7, Trunc, -2.0),
            (-0.5, Trunc, 0.0),
            (2.5, HalfEven, 2.0),
            (3.5, HalfEven, 4.0),
            (-2.5, HalfEven, -2.0),
            (-0.5, HalfEven, 0.0),
            (2.7, HalfEven, 3.0),
        ];
        for (x, mode, want) in cases {
            assert_eq!(rounded(x, mode), want, "{x} {mode:?}");
        }
        let u = IntEncoding::Unsigned;
        assert!(f64_to_int(-3.7, 8, u, "x", Trunc).is_err());
        assert!(f64_to_int(-3.7, 8, u, "x", HalfAway).is_err());
        assert_eq!(f64_to_int(2.5, 8, u, "x", Trunc).unwrap(), 2);
        assert!(rounded(f64::NEG_INFINITY, HalfUp).is_infinite());
    }

    /// A calibrated value decoded into an unsigned integer type that
    /// rounds below 0 is out of range under every rounding, half up too,
    /// never made 0; one that rounds to 0 is 0. So is an algorithm's
    /// output made an unsigned integer type.
    #[test]
    fn negative_decoded_values_are_out_of_range_for_unsigned_types() {
        use Rounding::*;
        let out = |r: Result<f64>| {
            matches!(r, Err(PacketError::OutOfRange { field: "x" }))
        };
        let failed = Derived::Failed(OutputError::OutOfRange);
        for mode in [HalfUp, HalfAway, HalfEven, Trunc] {
            for y in [-3.5, -3.7, -1.0] {
                assert!(
                    out(round_to_int(y, 0.0, 256.0, "x", mode)),
                    "{y} {mode:?}"
                );
                assert_eq!(
                    derive_int(Some(y), 0.0, 255.0, mode),
                    failed,
                    "{y} {mode:?}"
                );
            }
            assert_eq!(round_to_int(-0.3, 0.0, 256.0, "x", mode).unwrap(), 0.0);
            assert_eq!(
                derive_int(Some(-0.3), 0.0, 255.0, mode),
                Derived::Int(0)
            );
        }
        assert!(out(round_to_int(-0.6, 0.0, 256.0, "x", HalfUp)));
        assert_eq!(round_to_int(-0.5, 0.0, 256.0, "x", HalfUp).unwrap(), 0.0);
    }

    /// A raw value encoded into an unsigned field that rounds below 0 is
    /// out of range under every rounding, half up too, never written as
    /// 0; one that rounds to 0 is written as 0.
    #[test]
    fn negative_raw_values_are_out_of_range_for_unsigned_fields() {
        use Rounding::*;
        let u = IntEncoding::Unsigned;
        let out = |r: Result<u64>| {
            matches!(r, Err(PacketError::OutOfRange { field: "x" }))
        };
        let out_wide = |r: Result<u128>| {
            matches!(r, Err(PacketError::OutOfRange { field: "x" }))
        };
        for mode in [HalfUp, HalfAway, HalfEven, Trunc] {
            for x in [-30.0, -3.7, -1.0] {
                assert!(out(f64_to_int(x, 16, u, "x", mode)), "{x} {mode:?}");
                assert!(
                    out_wide(f64_to_wide(x, 100, u, "x", mode)),
                    "{x} {mode:?}"
                );
            }
            assert_eq!(f64_to_int(-0.3, 16, u, "x", mode).unwrap(), 0);
            assert_eq!(f64_to_wide(-0.3, 100, u, "x", mode).unwrap(), 0);
        }
        // -0.5 rounds to 0 half up, half to even and towards zero, and to
        // -1 half away from zero; -0.6 rounds to -1 half up.
        for mode in [HalfUp, HalfEven, Trunc] {
            assert_eq!(f64_to_int(-0.5, 16, u, "x", mode).unwrap(), 0);
        }
        assert!(out(f64_to_int(-0.5, 16, u, "x", HalfAway)));
        assert!(out(f64_to_int(-0.6, 16, u, "x", HalfUp)));
        assert!(out_wide(f64_to_wide(-0.6, 100, u, "x", HalfUp)));
    }

    /// A batch's 32-bit length bounds its capacity, and a larger one is
    /// refused rather than lowered.
    #[test]
    fn a_batch_holds_what_its_length_can_say() {
        assert_eq!(Batch::with_capacity(0).capacity(), 0);
    }

    /// See [`a_batch_holds_what_its_length_can_say`].
    #[cfg(target_pointer_width = "64")]
    #[test]
    #[should_panic(expected = "a batch's capacity is at most")]
    fn a_batch_larger_than_its_length_can_say_is_refused() {
        Batch::with_capacity(u32::MAX as usize + 1);
    }

    #[test]
    fn bit_fields_round_trip() {
        let mut buf = Buffer::with_capacity(16);
        let mut w = BitWriter::new(&mut buf);
        w.be(3, 5).unwrap();
        w.be(11, 0x5a5).unwrap();
        w.be_or_le(32, true, 0x0102_0304).unwrap();
        w.be(64, u64::MAX - 1).unwrap();
        let mut r = BitReader::new(buf.as_bytes());
        assert_eq!(r.be(3, "a").unwrap(), 5);
        assert_eq!(r.be(11, "b").unwrap(), 0x5a5);
        assert_eq!(r.be_or_le(32, true, "c").unwrap(), 0x0102_0304);
        assert_eq!(r.be(64, "d").unwrap(), u64::MAX - 1);
        assert_eq!(r.be(8, "e"), Err(PacketError::Truncated { field: "e" }));
    }

    #[test]
    fn signed_encodings() {
        use IntEncoding::*;
        for enc in [TwosComplement, SignMagnitude, OnesComplement] {
            for v in [-127i64, -1, 0, 1, 127] {
                let raw = from_signed(v, 8, enc, "x").unwrap();
                assert_eq!(to_signed(raw, 8, enc), v, "{enc:?} {v}");
            }
            assert!(from_signed(128, 8, enc, "x").is_err());
        }
        assert_eq!(from_signed(-128, 8, TwosComplement, "x"), Ok(0x80));
        assert_eq!(to_signed(u64::MAX, 64, TwosComplement), -1);
    }

    #[test]
    fn seeking_from_the_end_goes_back_only_when_asked() {
        // Two bytes read, then a place 16 bits before the end of three:
        // back over the second byte.
        let data = [0x11, 0x22, 0x33];
        let mut r = BitReader::new(&data);
        assert_eq!(r.be(16, "x"), Ok(0x1122));
        assert_eq!(
            r.seek_end(16, "y"),
            Err(PacketError::BadPosition { field: "y" })
        );
        r.seek_end_back(16, "y").unwrap();
        assert_eq!(r.be(16, "y"), Ok(0x2233));
        // Before the packet's start, it fails either way.
        let mut r = BitReader::new(&data);
        assert_eq!(
            r.seek_end_back(32, "y"),
            Err(PacketError::BadPosition { field: "y" })
        );
    }

    #[test]
    fn binary_not_whole_bytes() {
        // 12 bits ABC after 3 bits 101: held right-aligned as 0A BC.
        let data = [0b1011_0101, 0b0111_1000, 0b0000_0000];
        let mut r = BitReader::new(&data);
        assert_eq!(r.be(3, "x"), Ok(0b101));
        assert_eq!(r.binary(12, "b").unwrap(), [0x0a, 0xbc]);
        assert_eq!(r.position(), 15);
        let mut r = BitReader::new(&data);
        r.be(3, "x").unwrap();
        let mut out = [0u8; 2];
        r.binary_to(12, &mut out, "b").unwrap();
        assert_eq!(out, [0x0a, 0xbc]);
        let mut buf = Buffer::with_capacity(3);
        let mut w = BitWriter::new(&mut buf);
        w.be(3, 0b101).unwrap();
        write_binary_bits(&mut w, &[0x0a, 0xbc], 12, "b").unwrap();
        assert_eq!(buf.as_bytes(), &data[..2]);
        // A bit above the field's 12 is set: not a 12-bit value.
        let mut w = BitWriter::new(&mut buf);
        assert_eq!(
            write_binary_bits(&mut w, &[0x1a, 0xbc], 12, "b"),
            Err(PacketError::OutOfRange { field: "b" })
        );
        // Least significant bit first: 3 bits sent 1, 1, 0 are 0b011.
        let mut r = BitReader::new(&[0b1100_0000]);
        r.set_lsb(true);
        assert_eq!(r.binary(3, "b").unwrap(), [0b011]);
        // The packet ends first.
        let mut r = BitReader::new(&[0]);
        assert_eq!(
            r.binary(12, "b"),
            Err(PacketError::Truncated { field: "b" })
        );
    }

    #[test]
    fn bytes_and_zeros_overwrite() {
        // Aligned and unaligned, and over bits written before a seek back.
        let mut buf = Buffer::with_capacity(16);
        let mut w = BitWriter::new(&mut buf);
        w.bytes(&[0xff; 6]).unwrap();
        w.seek(0, 0, "x").unwrap();
        w.bytes(&[0x12, 0x34]).unwrap();
        w.be(3, 0b101).unwrap();
        w.bytes(&[0xab]).unwrap();
        w.zeros(13).unwrap();
        w.be(4, 0).unwrap();
        assert_eq!(buf.as_bytes(), &[0x12, 0x34, 0xb5, 0x60, 0x00, 0x0f]);
        let mut w = BitWriter::new(&mut buf);
        w.be(4, 0xf).unwrap();
        w.zeros(2).unwrap();
        // Writing nothing past the end does not extend the packet.
        w.skip(18, "x").unwrap();
        w.zeros(0).unwrap();
        w.bytes(&[]).unwrap();
        assert_eq!(buf.as_bytes(), &[0xf0]);
    }

    #[test]
    fn huge_lengths_are_truncated() {
        // n * 8 would overflow usize; this must be an error, not a panic.
        let data = [0u8; 4];
        let mut r = BitReader::new(&data);
        assert_eq!(
            r.bytes(1 << 61, "x"),
            Err(PacketError::Truncated { field: "x" })
        );
        assert_eq!(
            r.bytes(usize::MAX, "x"),
            Err(PacketError::Truncated { field: "x" })
        );
        // A 72-bit size tag: zero high bits, then the 64 that hold 2.
        let data = [0, 0, 0, 0, 0, 0, 0, 0, 2, b'h', b'i'];
        let spec = StringSpec {
            fixed_bits: None,
            max_bits: 88,
            terminator: None,
            size_tag_bits: 72,
            tag_little: false,
            tag_unit: TagUnit::Bytes,
            must_fill: false,
            always_terminated: false,
            sized: false,
            charset: Charset::Utf8,
        };
        let mut r = BitReader::new(&data);
        assert_eq!(read_string(&mut r, &spec, "s").as_deref(), Ok("hi"));
        // Bits above the 64 that are not zero: too long for any field.
        let data = [1, 0, 0, 0, 0, 0, 0, 0, 2, b'h', b'i'];
        assert_eq!(
            read_string(&mut BitReader::new(&data), &spec, "s"),
            Err(PacketError::TooLong { field: "s" })
        );
        let mut buf = Buffer::with_capacity(11);
        let mut w = BitWriter::new(&mut buf);
        write_string(&mut w, &spec, "hi", "s").unwrap();
        assert_eq!(buf.as_bytes(), &[0, 0, 0, 0, 0, 0, 0, 0, 2, b'h', b'i']);
        // A 32-bit size tag claiming 4 GiB is too long for a 64-bit field.
        let data = [0xff, 0xff, 0xff, 0xff, 0, 0, 0, 0];
        let spec = StringSpec {
            fixed_bits: Some(64),
            max_bits: 64,
            terminator: None,
            size_tag_bits: 32,
            tag_little: false,
            tag_unit: TagUnit::Bytes,
            must_fill: false,
            always_terminated: false,
            sized: false,
            charset: Charset::Utf8,
        };
        assert_eq!(
            read_string(&mut BitReader::new(&data), &spec, "s"),
            Err(PacketError::TooLong { field: "s" })
        );
    }

    #[test]
    fn binary32_rounding() {
        // The C and Python runtimes must give the same bits.
        assert_eq!(float_to_raw(3.4028235e38, 32), 0x7f7f_ffff);
        assert_eq!(float_to_raw(-3.4028235e38, 32), 0xff7f_ffff);
        assert_eq!(float_to_raw(3.402_823_567_797_336_2e38, 32), 0x7f7f_ffff);
        assert_eq!(float_to_raw(3.402_823_567_797_336_6e38, 32), 0x7f80_0000);
        assert_eq!(float_to_raw(1e39, 32), 0x7f80_0000);
        assert_eq!(float_to_raw(-1e39, 32), 0xff80_0000);
    }

    #[test]
    fn float_fit_refuses_only_what_rounds_to_infinity() {
        // A binary32 rounds to infinity from 2**128 - 2**103, half an ulp
        // above its largest value, ties to even; below, to that value.
        let edge = 2f64.powi(128) - 2f64.powi(103);
        let below = edge - 2f64.powi(76);
        assert_eq!(float_fit(below, 32, "F"), Ok(below));
        assert_eq!(float_fit(-below, 32, "F"), Ok(-below));
        for x in [edge, -edge, 1e300] {
            assert_eq!(
                float_fit(x, 32, "F"),
                Err(PacketError::OutOfRange { field: "F" }),
                "{x}"
            );
        }
        // A binary16's largest is 65504, and 65520 rounds to infinity.
        assert_eq!(float_fit(65519.0, 16, "F"), Ok(65519.0));
        assert!(float_fit(65520.0, 16, "F").is_err());
        // Infinities and NaN are no overflow, and a double never is.
        for x in [f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(float_fit(x, 32, "F"), Ok(x));
        }
        assert!(float_fit(f64::NAN, 32, "F").unwrap().is_nan());
        assert_eq!(float_fit(f64::MAX, 64, "F"), Ok(f64::MAX));
        assert_eq!(float_fit(f64::MAX, 80, "F"), Ok(f64::MAX));
    }

    #[test]
    fn float_formats_match_their_standards() {
        use FloatFormat::*;
        let u = 2f64.powi(-23);
        // MIL-STD-1750A's own examples.
        for (x, raw) in [
            ((1.0 - u) * 2f64.powi(127), 0x7fff_ff7f),
            (0.625 * 16.0, 0x5000_0004),
            (0.25, 0x4000_00ff),
            (0.5 * 2f64.powi(-128), 0x4000_0080),
            (-1.0, 0x8000_0000),
            (-(0.5 + u) * 2f64.powi(-128), 0xbfff_ff80),
            (-(0.75 + u) * 16.0, 0x9fff_ff04),
        ] {
            assert_eq!(float_encode(Mil1750a, 32, x, "f"), Ok(raw), "{x}");
            assert_eq!(float_decode(Mil1750a, 32, raw, "f"), Ok(x));
        }
        assert_eq!(float_encode(Mil1750a, 48, -1.0, "f"), Ok(0x8000_0000_0000));
        assert_eq!(float_encode(Ibm, 32, -118.625, "f"), Ok(0xc276_a000));
        assert_eq!(float_encode(Dec, 32, 1.0, "f"), Ok(0x4080_0000));
        assert_eq!(
            float_decode(Dec, 32, 0x8000_0000, "f"),
            Err(PacketError::InvalidValue { field: "f" })
        );
        assert_eq!(float_encode(Ti, 32, -1.0, "f"), Ok(0xff80_0000));
        assert_eq!(float_encode(Ti, 32, 0.0, "f"), Ok(0x8000_0000));
        assert_eq!(
            float_encode(Ieee, 80, 1.0, "f"),
            Ok(0x3fff_8000_0000_0000_0000)
        );
        assert_eq!(float_encode(Ieee, 16, 65520.0, "f"), Ok(0x7c00));
        for x in [1.0 / 3.0, -2.5e-310, 1e300] {
            for bits in [80, 128] {
                let raw = float_encode(Ieee, bits, x, "f").unwrap();
                assert_eq!(float_decode(Ieee, bits, raw, "f"), Ok(x));
            }
        }
        // A finite value beyond a double's range, 2 to the 1024th, is
        // refused rather than held as an infinity; an infinity or NaN in
        // the field is decoded as it is.
        let big80 = (0x3fffu128 + 1024) << 64 | 1 << 63;
        let big128 = (0x3fffu128 + 1024) << 112;
        for (bits, raw) in [(80, big80), (128, big128)] {
            assert_eq!(
                float_decode(Ieee, bits, raw, "f"),
                Err(PacketError::OutOfRange { field: "f" })
            );
            let neg = raw | 1 << (bits - 1);
            assert_eq!(
                float_decode(Ieee, bits, neg, "f"),
                Err(PacketError::OutOfRange { field: "f" })
            );
        }
        let inf80 = 0x7fffu128 << 64 | 1 << 63;
        let inf128 = 0x7fffu128 << 112;
        for (bits, raw) in [(80, inf80), (128, inf128)] {
            assert_eq!(float_decode(Ieee, bits, raw, "f"), Ok(f64::INFINITY));
            let nan = float_decode(Ieee, bits, raw | 1, "f").unwrap();
            assert!(nan.is_nan(), "{bits}");
        }
    }

    /// The bit at position `t` of a field, by the rule XTCE and the CCSDS
    /// Green Book give, worked out bit by bit apart from the runtime's
    /// group-at-a-time code.
    ///
    /// # Arguments
    ///
    /// * `v`     - The value.
    /// * `n`     - The field's size in bits.
    /// * `t`     - The position in the field, 0 first.
    /// * `lsb`   - Whether each group's first bit is its least significant.
    /// * `order` - The order in which the groups combine.
    ///
    /// # Returns
    ///
    /// The bit, 0 or 1.
    fn oracle_bit(v: u128, n: u32, t: u32, lsb: bool, order: ByteOrder) -> u8 {
        let (j, i, groups) = (t / 8, t % 8, n.div_ceil(8));
        let m = if j + 1 < groups || n.is_multiple_of(8) {
            8
        } else {
            n % 8
        };
        let low = match order {
            ByteOrder::Big if j + 1 == groups => 0,
            ByteOrder::Big => n - 8 * (j + 1),
            ByteOrder::Little => 8 * j,
            ByteOrder::List(l) => 8 * u32::from(l[j as usize]),
        };
        ((v >> (low + if lsb { i } else { m - 1 - i })) & 1) as u8
    }

    /// Checks one field against `oracle_bit`: written between ones at bit
    /// `p`, then read back.
    ///
    /// # Arguments
    ///
    /// * `v`     - The value; only its low `n` bits count.
    /// * `n`     - The field's size in bits, 1 to 128.
    /// * `p`     - Where it starts, in bits.
    /// * `lsb`   - Whether each group's first bit is its least significant.
    /// * `order` - The order in which the groups combine.
    fn order_case(v: u128, n: u32, p: usize, lsb: bool, order: ByteOrder) {
        let v = if n == 128 { v } else { v & ((1u128 << n) - 1) };
        let mut buf = Buffer::with_capacity(32);
        let mut w = BitWriter::new(&mut buf);
        for _ in 0..p {
            w.be(1, 1).unwrap();
        }
        w.ordered(n, lsb, order, v).unwrap();
        w.be(8, 0xff).unwrap();
        let total = p + n as usize + 8;
        let mut want = vec![0u8; total.div_ceil(8)];
        for k in 0..total {
            let bit = if k < p || k >= p + n as usize {
                1
            } else {
                oracle_bit(v, n, (k - p) as u32, lsb, order)
            };
            want[k / 8] |= bit << (7 - k % 8);
        }
        let what = format!("{n} bits at {p}, lsb {lsb}, {order:?}");
        assert_eq!(buf.as_bytes(), &want[..], "{what}");
        let mut r = BitReader::new(buf.as_bytes());
        r.seek(0, p as i64, "f").unwrap();
        assert_eq!(r.ordered(n, lsb, order, "f"), Ok(v), "{what}");
    }

    /// Every bit and byte order XTCE allows, for sizes 1 to 128 at every
    /// start within two bytes: big endian and most significant bit first
    /// at any size, and the other orders, and byte order lists, for whole
    /// bytes or a byte or less.
    #[test]
    fn every_bit_and_byte_order() {
        let lists: [&[u8]; 5] =
            [&[0, 1], &[1, 2, 0], &[2, 3, 0, 1], &[4, 0, 3, 1, 2], &[]];
        let mut seed = 0x9e37_79b9_7f4a_7c15_f39c_c060_5ced_c834u128;
        for n in 1..=128u32 {
            for p in 0..16 {
                seed = seed
                    .wrapping_mul(0x2360_ed05_1fc6_5da4_4385_df64_9fcc_f645)
                    .wrapping_add(0x5851_f42d_4c95_7f2d_1405_7b7e_f767_814f);
                let v = seed;
                order_case(v, n, p, false, ByteOrder::Big);
                if n <= 8 || n % 8 == 0 {
                    order_case(v, n, p, true, ByteOrder::Big);
                    order_case(v, n, p, false, ByteOrder::Little);
                    order_case(v, n, p, true, ByteOrder::Little);
                }
                if let Some(l) = lists.get((n / 8).wrapping_sub(2) as usize) {
                    if n % 8 == 0 && !l.is_empty() {
                        order_case(v, n, p, false, ByteOrder::List(l));
                        order_case(v, n, p, true, ByteOrder::List(l));
                    }
                }
            }
        }
        // The Green Book's example: 24 bits, least significant bit first,
        // bytes most significant first: each byte reversed in the stream.
        let mut buf = Buffer::with_capacity(4);
        let mut w = BitWriter::new(&mut buf);
        w.ordered(24, true, ByteOrder::List(&[2, 1, 0]), 0x01_0203)
            .unwrap();
        assert_eq!(buf.as_bytes(), &[0x80, 0x40, 0xc0]);
    }

    /// space_packet_parser's little-endian layout, for `--resolve-open
    /// partial-byte-order:padded-bytes-reversed`, gives the values it gave for
    /// tests/interop's orders.xtce (space_packet_parser 6.2.0).
    /// Yamcs's little-endian layout, for `--match-implementation
    /// partial-byte-order:yamcs`, gives the values Yamcs 5.14.1 gave for
    /// tests/interop's orders.xtce, and writes them back as they were.
    #[test]
    fn yamcs_little_endian() {
        const SIZES: [u32; 8] = [3, 13, 12, 4, 8, 16, 5, 11];
        let data = [0x01, 0x23, 0x45, 0x67, 0x89, 0xab, 0xcd, 0xef, 0x01];
        let yamcs = [0x1, 0x460, 0x745, 0x6, 0x89, 0xcdab, 0xf, 0xf];
        let mut r = BitReader::new(&data);
        for (n, v) in SIZES.iter().zip(yamcs) {
            assert_eq!(r.le_yamcs(*n, "f"), Ok(v), "{n}");
        }
        let mut buf = Buffer::with_capacity(9);
        let mut w = BitWriter::new(&mut buf);
        for (n, v) in SIZES.iter().zip(yamcs) {
            w.le_yamcs(*n, v).unwrap();
        }
        assert_eq!(buf.as_bytes(), &data);
    }

    /// A 12-bit value filling bytes from their least significant bit, as
    /// `--resolve-open partial-byte-order:lsb-first-fill` lays it out,
    /// leaves the second byte's four most significant bits unused: those
    /// are the bits `used_checked_fill` checks, not the four least
    /// significant ones, which hold the value's.
    #[test]
    fn unused_bits_after_a_filled_value() {
        let read = |data: &[u8], fill: bool| {
            let mut r = BitReader::new(data);
            r.set_check_unused(true);
            let v = r.le_yamcs(12, "v").unwrap();
            let used = if fill {
                r.used_checked_fill("p")
            } else {
                r.used_checked("p")
            };
            (v, used)
        };
        assert_eq!(read(&[0xbc, 0x0a], true), (0xabc, Ok(2)));
        let unused = || Err(PacketError::Unused { field: "p" });
        assert_eq!(read(&[0xbc, 0x1a], true), (0xabc, unused()));
        // Read most significant bit first, the value's own bits fail.
        assert_eq!(read(&[0xbc, 0x0a], false).1, unused());
        // Unchecked, nothing fails.
        let mut r = BitReader::new(&[0xbc, 0xfa]);
        r.le_yamcs(12, "v").unwrap();
        assert_eq!(r.used_checked_fill("p"), Ok(2));
    }

    #[test]
    fn spp_little_endian() {
        const SIZES: [u32; 8] = [3, 13, 12, 4, 8, 16, 5, 11];
        let data = [0x01, 0x23, 0x45, 0x67, 0x89, 0xab, 0xcd, 0xef, 0x01];
        let spp = [0x0, 0x2301, 0x5604, 0x7, 0x89, 0xcdab, 0x1d, 0x107];
        let mut r = BitReader::new(&data);
        for (n, v) in SIZES.iter().zip(spp) {
            assert_eq!(r.le_spp(*n, "f"), Ok(v), "{n}");
        }
        // 13 bits read as 0x2301 (0x0123 swapped), but none as 0x00ff,
        // whose bytes swapped need 16 bits.
        let mut buf = Buffer::with_capacity(4);
        let mut w = BitWriter::new(&mut buf);
        assert_eq!(w.le_spp(13, 0x2301, "f"), Ok(()));
        assert_eq!(
            w.le_spp(13, 0x00ff, "f"),
            Err(PacketError::OutOfRange { field: "f" })
        );
        let mut r = BitReader::new(buf.as_bytes());
        assert_eq!(r.le_spp(13, "f"), Ok(0x2301));
    }

    /// Up to 64 bits, the 64-bit space_packet_parser little-endian reads,
    /// writes and byte swaps give what the 128-bit ones do.
    #[test]
    fn spp_little_endian_agrees_with_wide() {
        let data = [0x81, 0x23, 0x45, 0x67, 0x89, 0xab, 0xcd, 0xef, 0xfe];
        let values = [
            0,
            1,
            0x7f,
            0xff,
            0x0100,
            0x2301,
            0x00ff,
            0x8000_0000_0000_0001,
            0x0123_4567_89ab_cdef,
            u64::MAX,
        ];
        for bits in 1..=64u32 {
            for start in 0..8 {
                let mut r = BitReader::new(&data);
                let mut q = BitReader::new(&data);
                r.skip(start, "f").unwrap();
                q.skip(start, "f").unwrap();
                let got = r.le_spp(bits, "f");
                let wide = q.le_spp_wide(bits, "f").map(|v| v as u64);
                assert_eq!(got, wide, "{bits} bits from {start}");
                assert_eq!(r.position(), q.position(), "{bits}");
            }
            for &v in &values {
                assert_eq!(
                    swap_bytes_padded(v, bits),
                    swap_bytes_padded_wide(v.into(), bits) as u64,
                    "{bits} bits, {v:#x}"
                );
                let mut b1 = Buffer::with_capacity(9);
                let mut b2 = Buffer::with_capacity(9);
                let mut w1 = BitWriter::new(&mut b1);
                let mut w2 = BitWriter::new(&mut b2);
                w1.be(3, 0b101).unwrap();
                w2.be(3, 0b101).unwrap();
                let one = w1.le_spp(bits, v, "f");
                let two = w2.le_spp_wide(bits, v.into(), "f");
                assert_eq!(one, two, "{bits} bits, {v:#x}");
                assert_eq!(b1.as_bytes(), b2.as_bytes(), "{bits}, {v:#x}");
            }
        }
        // A buffer too small for the field fails the same way.
        let mut b1 = Buffer::with_capacity(1);
        let mut b2 = Buffer::with_capacity(1);
        let one = BitWriter::new(&mut b1).le_spp(16, 0x0102, "f");
        let two = BitWriter::new(&mut b2).le_spp_wide(16, 0x0102, "f");
        assert_eq!(one, two);
        // As does a packet too short for it.
        let one = BitReader::new(&data[..1]).le_spp(16, "f");
        let two = BitReader::new(&data[..1]).le_spp_wide(16, "f");
        assert_eq!(one, two.map(|v| v as u64));
    }

    #[test]
    fn byte_and_bit_orders() {
        let mut buf = Buffer::with_capacity(16);
        let mut w = BitWriter::new(&mut buf);
        // Least significant bit first, little endian, in CCSDS bit
        // numbering: each field's first bit sent is its least significant.
        w.ordered(3, true, ByteOrder::Little, 0b101).unwrap();
        w.ordered(13, true, ByteOrder::Little, 0x1abc).unwrap();
        w.ordered(32, false, ByteOrder::List(&[2, 3, 0, 1]), 0x0a0b_0c0d)
            .unwrap();
        assert_eq!(buf.as_bytes(), &[0xa7, 0xab, 0x0b, 0x0a, 0x0d, 0x0c]);
        let mut r = BitReader::new(buf.as_bytes());
        assert_eq!(r.ordered(3, true, ByteOrder::Little, "a"), Ok(0b101));
        assert_eq!(r.ordered(13, true, ByteOrder::Little, "b"), Ok(0x1abc));
        assert_eq!(
            r.ordered(32, false, ByteOrder::List(&[2, 3, 0, 1]), "c"),
            Ok(0x0a0b_0c0d)
        );
    }

    #[test]
    fn bcd() {
        assert_eq!(bcd_decode(0x1234, 16, true, "x"), Ok(1234));
        assert_eq!(bcd_decode(0x0102, 16, false, "x"), Ok(12));
        assert_eq!(
            bcd_decode(0x1a, 8, true, "x"),
            Err(PacketError::InvalidValue { field: "x" })
        );
        assert_eq!(bcd_encode(1234, 16, true, "x"), Ok(0x1234));
        assert_eq!(bcd_encode(99, 16, false, "x"), Ok(0x0909));
        assert!(bcd_encode(100, 16, false, "x").is_err());
        // bcd-size:nibbles: packed BCD of 12 bits holds 3 digits; BCD of
        // 12 bits a 4-bit digit first, then a byte, and of 4 bits one
        // digit.
        assert_eq!(bcd_decode(0x123, 12, true, "x"), Ok(123));
        assert_eq!(bcd_encode(123, 12, true, "x"), Ok(0x123));
        assert!(bcd_encode(1000, 12, true, "x").is_err());
        assert_eq!(bcd_decode(0x107, 12, false, "x"), Ok(17));
        assert_eq!(bcd_encode(17, 12, false, "x"), Ok(0x107));
        assert_eq!(bcd_encode(99, 12, false, "x"), Ok(0x909));
        assert!(bcd_encode(100, 12, false, "x").is_err());
        assert_eq!(
            bcd_decode(0xA07, 12, false, "x"),
            Err(PacketError::InvalidValue { field: "x" })
        );
        assert_eq!(
            bcd_decode(0x117, 12, false, "x"),
            Err(PacketError::InvalidValue { field: "x" })
        );
        assert_eq!(bcd_decode(0x7, 4, false, "x"), Ok(7));
        assert_eq!(bcd_encode(7, 4, false, "x"), Ok(0x7));
        assert!(bcd_encode(10, 4, false, "x").is_err());
        assert_eq!(bcd_encode(u64::MAX, 64, true, "x").ok(), None);
        // The same of more than 64 bits: 68 bits of BCD hold 9 digits, a
        // 4-bit one then 8 bytes.
        let raw = (5u128 << 64) | 0x0102_0304_0506_0708;
        assert_eq!(wide_bcd_decode(raw, 68, false, "x"), Ok(512_345_678));
        assert_eq!(wide_bcd_encode(512_345_678, 68, false, "x"), Ok(raw));
        assert!(wide_bcd_encode(1_000_000_000, 68, false, "x").is_err());
        assert_eq!(
            wide_bcd_decode(0x1_2345_6789_0123_4567, 68, true, "x"),
            Ok(12_345_678_901_234_567)
        );
    }

    #[test]
    fn dynamic_sizes() {
        assert_eq!(dynamic_size(5.0, 1.0, -1.0, 1, 10, "f"), Ok(4));
        assert_eq!(dynamic_size(24.0, 1.0, 0.0, 8, 3, "f"), Ok(3));
        assert_eq!(dynamic_size(3.0, 8.0, 0.0, 8, 3, "f"), Ok(3));
        for (x, slope, unit, max) in [
            (0.0, 1.0, 1, 10),      // negative after the intercept
            (12.0, 1.0, 1, 10),     // more than max
            (5.0, 0.5, 1, 10),      // not whole
            (12.0, 1.0, 8, 10),     // not whole bytes
            (f64::NAN, 1.0, 1, 10), // not a number
        ] {
            let intercept = if x == 0.0 { -1.0 } else { 0.0 };
            assert_eq!(
                dynamic_size(x, slope, intercept, unit, max, "f"),
                Err(PacketError::BadSize { field: "f" })
            );
        }
    }

    #[test]
    fn splines_invert() {
        let pts = [(0.0, -50.0), (128.0, 0.0), (255.0, 100.0)];
        let y = spline(200.0, &pts, 1, false, "t").unwrap();
        let x = spline_inverse(y, &pts, false, "t").unwrap();
        assert!((x - 200.0).abs() < 1e-9);
        assert!(spline(300.0, &pts, 1, false, "t").is_err());
        assert_eq!(spline(10.0, &pts, 0, false, "t").unwrap(), -50.0);
    }

    #[test]
    fn messages_for_names_known_only_at_run_time() {
        let errors = [
            PacketError::Truncated { field: "f" },
            PacketError::Mismatch {
                container: "c",
                criterion: "x == 1",
            },
            PacketError::NoAlgorithm { name: "h" },
            PacketError::Unset { field: "f" },
            PacketError::PartWord {
                field: "f",
                bits: 12,
                word: 8,
            },
            PacketError::ShortArray {
                field: "v",
                index: 3,
                size: 2,
            },
        ];
        for e in errors {
            let (a, b) = e.names();
            let (bits, word) = e.numbers();
            let mut text = String::new();
            write_error_message(e.kind(), a, b, [&bits, &word], &mut text)
                .unwrap()
                .unwrap();
            assert_eq!(text, e.to_string());
            assert!(PacketError::KINDS.contains(&e.kind()));
        }
        let mut text = String::new();
        assert!(write_error_message("Nonsense", "", "", [&0, &0], &mut text)
            .is_none());
    }

    #[test]
    fn an_assigned_element_past_the_end_is_a_short_array() {
        // Undefined 175's refuse-if-short: the element at place 1 of an
        // array of one element.
        assert_eq!(assigned_element(2, 1, "v"), Ok(()));
        let e = assigned_element(1, 1, "v").unwrap_err();
        assert_eq!(
            e,
            PacketError::ShortArray {
                field: "v",
                index: 1,
                size: 1
            }
        );
        let text = e.to_string();
        assert!(text.contains("v has 1 element(s)"), "{text}");
        assert!(text.contains("at place 1"), "{text}");
    }

    #[test]
    fn nothing_is_read_past_the_end() {
        let data = [0u8; 2];
        let mut r = BitReader::new(&data);
        r.seek(24, 0, "s").unwrap();
        let truncated = PacketError::Truncated { field: "f" };
        assert_eq!(r.bytes(0, "f"), Err(truncated.clone()));
        assert_eq!(r.be(0, "f"), Err(truncated));
        let mut r = BitReader::new(&data);
        r.seek(16, 0, "s").unwrap();
        assert_eq!(r.bytes(0, "f"), Ok(Vec::new()));
    }

    #[test]
    fn a_reader_resumes_where_it_was() {
        let data = [0xab, 0xcd, 0xef];
        let mut r = BitReader::new(&data);
        assert_eq!(r.be(4, "f"), Ok(0xa));
        r.set_lsb(true);
        let (d, st) = (r.data(), r.state());
        let mut again = BitReader::resume(d, st);
        assert_eq!(again.be(8, "f"), Ok(0xbc));
        assert_eq!(again.state().pos, 12);
        assert!(again.state().lsb);
    }

    #[test]
    fn a_writer_resumes_where_it_was() {
        let mut buf = Buffer::with_capacity(4);
        let pos = {
            let mut w = BitWriter::new(&mut buf);
            w.be(4, 0xa).unwrap();
            w.position()
        };
        let mut w = BitWriter::resume(&mut buf, pos, false);
        w.be(12, 0xbcd).unwrap();
        assert_eq!(buf.as_bytes(), [0xab, 0xcd]);
    }

    #[test]
    fn segments_lay_out_as_they_are_gathered() {
        let b = segment_bytes(0x2d, 6);
        assert_eq!(b, [0xb4, 0, 0, 0, 0, 0, 0, 0]);
        let mut buf = Buffer::with_capacity(8);
        let mut w = BitWriter::new(&mut buf);
        w.be(6, 0x2d).unwrap();
        assert_eq!(w.segment_bits(6), 0x2d);
    }

    #[test]
    fn alarm_names_put_each_index_in_its_place() {
        let name = |p, i: &[u32]| {
            AlarmName {
                pattern: p,
                index: i,
            }
            .to_string()
        };
        assert_eq!(name("grid[][]", &[2, 5]), "grid[2][5]");
        assert_eq!(name("recs[].temp", &[3]), "recs[3].temp");
        assert_eq!(name("probes[].gains[]", &[1, 0]), "probes[1].gains[0]");
        assert_eq!(name("attitude.roll", &[]), "attitude.roll");
        // A missing index leaves its place as it is.
        assert_eq!(name("grid[][]", &[2]), "grid[2][]");
    }

    #[test]
    fn alarm_indices_count_from_each_start_the_last_fastest() {
        let mut out = [0u32; 2];
        alarm_index(7, 12, &[3, 4], &[0, 0], &mut out);
        assert_eq!(out, [1, 3]);
        alarm_index(7, 12, &[3, 4], &[1, 10], &mut out);
        assert_eq!(out, [2, 13]);
        // The varying dimension's size comes from the length.
        alarm_index(5, 6, &[2, 0], &[0, 0], &mut out);
        assert_eq!(out, [1, 2]);
        let mut one = [0u32; 1];
        alarm_index(4, 9, &[0], &[2], &mut one);
        assert_eq!(one, [6]);
    }

    #[test]
    fn alarms_hold_their_indices_and_clear() {
        let mut a = Alarms::<3>::new();
        a.push("grid[][]", &[0, 1], Some(AlarmLevel::Warning));
        a.push("mode", &[], None);
        assert_eq!(a.to_string(), "grid[0][1]=warning, mode=none");
        assert_eq!(a.as_slice()[0].indices(), &[0, 1]);
        a.push("x", &[], None);
        // Past its room, nothing more is kept.
        a.push("y", &[], None);
        assert_eq!(a.as_slice().len(), 3);
        a.clear();
        assert!(a.as_slice().is_empty());
    }

    #[test]
    fn alarm_states_keep_their_samples_in_any_storage() {
        let mut a = AlarmState::<2>::new();
        let mut v = AlarmStateIn::with_storage(vec![0.0; 2], vec![0.0; 2]);
        for (x, t) in [(1.0, 0.0), (2.0, 1.0), (4.0, 2.0)] {
            a.push(x, t);
            v.push(x, t);
        }
        let rule = ChangeRule {
            span: 2,
            per_second: true,
            ..ChangeRule::default()
        };
        assert_eq!(a.change(8.0, 3.0, rule), Delta::Change(3.0));
        assert_eq!(v.change(8.0, 3.0, rule), Delta::Change(3.0));
        let kept: Vec<_> = v.samples().collect();
        assert_eq!(kept, [(2.0, 1.0), (4.0, 2.0)]);
        assert_eq!(v.update(2, 1, 1), 2);
        assert_eq!((v.level(), v.runs()), (2, (1, 0)));
    }

    #[test]
    fn synchronizers_find_the_same_frames_in_any_storage() {
        let spec = FrameSpec {
            frame_bits: 16,
            pattern: &[0xa5],
            mask: &[0xff],
            pattern_bits: 8,
            location: 0,
            max_errors: 0,
            aperture: 0,
            verify: 1,
            check: 1,
            check_relock: false,
            frames_given: FramesGiven::FromLockingFrame,
            invert_after: 0,
            invert_fails: 0,
            invert_revert: false,
            pcm: Pcm::Nrzl,
            inverted: false,
            invert_bits: false,
            invert_start: false,
            start_one: false,
        };
        let data = [0x00, 0xa5, 0x01, 0xa5, 0x02, 0xa5, 0x03];
        let mut fixed = FrameSync::<128, 2>::new(spec);
        let bits = vec![0u8; spec.kept_bits()];
        let mut sized = FrameSyncIn::with_storage(spec, bits, vec![0u8; 2]);
        let (mut a, mut b) = (Vec::new(), Vec::new());
        assert_eq!(fixed.push(&data, |f| a.push(f.to_vec())), Ok(()));
        assert_eq!(sized.push(&data, |f| b.push(f.to_vec())), Ok(()));
        // Search finds A5 01's pattern and Verify A5 02's, which locks
        // the stream; A5 03's frame isn't complete.
        assert_eq!(a, [vec![0xa5, 0x02]]);
        assert_eq!(a, b);
    }

    /// A synchronizer's own InvertAlgorithm that gives no answer, or one
    /// that is no bit, stops it with a [`SyncError`], which names the
    /// stream and the algorithm as a [`PacketError`] of its kind, and
    /// whose message says what it was given and what it answered.
    #[test]
    fn an_invert_algorithm_that_fails_is_an_error() {
        /// An InvertAlgorithm that can't answer.
        fn fails(_: u8) -> Option<u8> {
            None
        }
        /// An InvertAlgorithm whose answer is no bit.
        fn two(_: u8) -> Option<u8> {
            Some(2)
        }
        let spec = FrameSpec {
            frame_bits: 16,
            pattern: &[0xa5],
            mask: &[0xff],
            pattern_bits: 8,
            location: 0,
            max_errors: 0,
            aperture: 0,
            verify: 1,
            check: 1,
            check_relock: false,
            frames_given: FramesGiven::FromLockingFrame,
            // One bit searched in vain inverts the stream.
            invert_after: 1,
            invert_fails: 0,
            invert_revert: false,
            pcm: Pcm::Nrzl,
            inverted: false,
            invert_bits: true,
            invert_start: false,
            start_one: false,
        };
        let data = [0x00, 0x5a, 0xfe];
        let mut s = FrameSync::<128, 2>::new(spec).with_invert(fails);
        let got = s.push(&data, |_| {});
        assert_eq!(got, Err(SyncError::Failed { given: 0 }));
        let e = got.unwrap_err().at("/S/Clear", "Invert");
        assert_eq!(e.kind(), "InvertFailed");
        assert_eq!(e.names(), ("/S/Clear", "Invert"));
        let text = e.to_string();
        assert!(text.contains("stream /S/Clear"), "{text}");
        assert!(text.contains("InvertAlgorithm Invert, given 0"), "{text}");
        let mut s = FrameSync::<128, 2>::new(spec).with_invert(two);
        let got = s.push(&data, |_| {});
        assert_eq!(
            got,
            Err(SyncError::NotABit {
                given: 0,
                answer: 2
            })
        );
        let e = got.unwrap_err().at("/S/Clear", "Invert");
        assert_eq!(e.kind(), "InvertAnswer");
        assert_eq!(e.numbers(), (0, 2));
        let text = e.to_string();
        assert!(text.contains("given 0, answered 2"), "{text}");
        // With no InvertAlgorithm, the complement can't fail.
        let mut s = FrameSync::<128, 2>::new(spec);
        assert_eq!(s.push(&data, |_| {}), Ok(()));
    }

    /// Inputs at which libm's and CORE-MATH's asinh differ in the last
    /// bit, about one in four of them.
    fn sweep() -> impl Iterator<Item = f64> {
        (0..1000).map(|i| 0.01 + f64::from(i) * 9.7e-4)
    }

    #[test]
    fn the_elementary_functions_are_libms_by_default() {
        for x in sweep() {
            let m = |op| math(op, x, 2.5).to_bits();
            assert_eq!(m(MathOperator::Asinh), libm::asinh(x).to_bits());
            assert_eq!(m(MathOperator::Sin), libm::sin(x).to_bits());
            assert_eq!(m(MathOperator::Pow), libm::pow(x, 2.5).to_bits());
            assert_eq!(m(MathOperator::RevPow), libm::pow(2.5, x).to_bits());
            assert_eq!(m(MathOperator::Atan2), libm::atan2(2.5, x).to_bits());
            let p = polynomial(x, &[(1.5, 0), (2.0, 1), (3.0, 3)]);
            let want = 1.5 + 2.0 * x + 3.0 * libm::pow(x, 3.0);
            assert_eq!(p.to_bits(), want.to_bits());
        }
    }

    #[test]
    fn only_the_elementary_functions_need_a_library() {
        use MathOperator::*;
        for op in [Pow, Ln, Exp, Sin, Atan2, Asinh] {
            assert!(op.is_elementary(), "{op:?}");
        }
        for op in [Div, Mod, Abs, Trunc, Factorial, Min, Max, BitAnd, Not] {
            assert!(!op.is_elementary(), "{op:?}");
        }
        assert!(!term_is_elementary(0) && !term_is_elementary(1));
        assert!(term_is_elementary(2) && term_is_elementary(-1));
    }

    #[test]
    fn a_custom_alarm_level_above_severe_is_an_error() {
        assert_eq!(alarm_level("A", "Level", 0), Ok(0));
        assert_eq!(alarm_level("A", "Level", MAX_ALARM_LEVEL), Ok(5));
        let e = alarm_level("A", "Level", 6).unwrap_err();
        assert_eq!(
            e,
            PacketError::AlarmLevel {
                field: "A",
                algorithm: "Level",
                level: 6
            }
        );
        let text = e.to_string();
        assert!(text.contains('A') && text.contains("Level"), "{text}");
        assert!(text.contains('6'), "{text}");
    }

    #[test]
    fn a_hook_answer_too_wide_for_a_byte_says_what_to_answer() {
        let invert = HookAnswer::Invert { given: 1 };
        assert_eq!(hook_byte(invert, 0), Ok(0));
        assert_eq!(hook_byte(invert, 255), Ok(255));
        assert_eq!(hook_byte(HookAnswer::AlarmLevel, 9), Ok(9));
        for v in [-1, 256, i64::MIN, i64::MAX] {
            let e = hook_byte(invert, v).unwrap_err();
            assert_eq!(
                e,
                WideAnswer {
                    of: invert,
                    answer: v
                }
            );
            let text = e.to_string();
            assert!(text.contains(&format!("answered {v}")), "{text}");
            assert!(text.contains("given 1"), "{text}");
            assert!(text.contains("must answer 0 or 1"), "{text}");
            let e = hook_byte(HookAnswer::AlarmLevel, v).unwrap_err();
            let text = e.to_string();
            assert!(text.contains(&format!("level {v}")), "{text}");
            assert!(text.contains("from 0 (normal) to 5"), "{text}");
        }
    }

    #[test]
    fn a_custom_checksum_that_fails_names_the_field_and_algorithm() {
        let data = [1u8, 2, 3];
        let r = BitReader::new(&data);
        assert_eq!(r.checksum_by(|_, _, _| Some(9), 0, 24, "S", "Sum"), Ok(9));
        assert_eq!(
            r.checksum_by(|_, _, _| None, 0, 24, "S", "Sum"),
            Err(PacketError::ChecksumFailed {
                field: "S",
                algorithm: "Sum"
            })
        );
    }

    #[cfg(feature = "coremath-c")]
    #[test]
    fn correctly_rounded_is_core_maths() {
        let mut differ = 0;
        for x in sweep() {
            let cr = |op| correctly_rounded(op, x, 2.5).to_bits();
            assert_eq!(cr(MathOperator::Asinh), core_math::asinh(x).to_bits());
            assert_eq!(cr(MathOperator::Pow), core_math::pow(x, 2.5).to_bits());
            assert_eq!(
                cr(MathOperator::Div),
                math(MathOperator::Div, x, 2.5).to_bits()
            );
            let p = correctly_rounded_polynomial(x, &[(3.0, 3)]);
            assert_eq!(p.to_bits(), (3.0 * core_math::pow(x, 3.0)).to_bits());
            if cr(MathOperator::Asinh)
                != math(MathOperator::Asinh, x, 0.0).to_bits()
            {
                differ += 1;
            }
        }
        // The two libraries are told apart, so a test of either is a test
        // of which one was called.
        assert!(differ > 100, "{differ}");
    }
}
