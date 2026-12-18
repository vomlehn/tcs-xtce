//! The resolutions of what XTCE leaves open, which `--resolve-open`
//! chooses: for each issue, a tag, and the ways tcs-xtce can take it, the
//! first the default. See "Where XTCE is undefined, incomplete,
//! ambiguous or contradictory" in docs/tcs-xtce.rst.
//!
//! Every issue but those in [`NO_REJECT`] has the resolution `reject`,
//! its default, which rejects a document only where the issue's readings
//! would give it different results, as unsupported rather than invalid.
//! An issue may be pinned to the resolution a tcs-xtce major version took
//! by default with `tcsxtce-<major>`, or every issue at once with
//! `all:tcsxtce-<major>`.

use crate::model::Error;

/// One issue XTCE leaves open, and how `--resolve-open` names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Issue {
    /// The issue's tag.
    pub tag: &'static str,
    /// Its resolutions, the default first.
    pub resolutions: &'static [&'static str],
    /// The first tcs-xtce major version that has the issue.
    pub since: u32,
    /// The resolution each tcs-xtce major version took by default, from
    /// `since` on, the one `tcsxtce-<major>` gives; a major version after
    /// the last listed takes the default, the first of `resolutions`.
    /// Where `reject` became the default in 1.0, the list holds major
    /// version 0's other default alone.
    pub versions: &'static [&'static str],
}

/// The issues whose default is not `reject`, as the user approved for each:
/// only a value a program gives or a packet holds relies on them, never a
/// document, so refusing the document would refuse every one that could
/// meet them. Their default refuses that value at run time.
pub const NO_REJECT: [&str; 2] = ["excluded-value", "spline-outside"];

/// Makes an issue that tcs-xtce has had since major version 0, with
/// its default the same in every version since.
///
/// # Arguments
///
/// * `tag`         - The issue's tag.
/// * `resolutions` - Its resolutions, the default first.
///
/// # Returns
///
/// The issue.
const fn issue(
    tag: &'static str,
    resolutions: &'static [&'static str],
) -> Issue {
    Issue {
        tag,
        resolutions,
        since: 0,
        versions: std::slice::from_ref(&resolutions[0]),
    }
}

/// Makes an issue that tcs-xtce has had since major version 0, whose
/// default is now `reject` but was another resolution before.
///
/// # Arguments
///
/// * `tag`         - The issue's tag.
/// * `resolutions` - Its resolutions, the default, `reject`, first.
/// * `versions`    - The resolution every tcs-xtce before 1.0 took by
///                   default, the one `tcsxtce-0` gives.
///
/// # Returns
///
/// The issue.
const fn was(
    tag: &'static str,
    resolutions: &'static [&'static str],
    versions: &'static [&'static str],
) -> Issue {
    Issue {
        tag,
        resolutions,
        since: 0,
        versions,
    }
}

/// Each issue, alphabetically by tag, as the manual's table of
/// `--resolve-open` lists them.
pub const ISSUES: [Issue; 220] = [
    // A comparison of a value that may be absent with another value of
    // the packet or with a constant (undefined 34): refused, absent below
    // every value and equal to another absent one, or false. tcs-xtce 0
    // read a comparison with a constant as optional does, and refused one
    // with another value, which tcsxtce-0 still does.
    was(
        "absent-compare",
        &["reject", "absent-lowest", "false"],
        &["absent-lowest"],
    ),
    // An abstract container or meta-command packed or unpacked as a packet
    // of its own (contradictory 61): refused at run time, as tcs-xtce 0
    // did, as the schema says one is never instantiated; or a packet of
    // its own entries, as the Green Book's inheritance example makes one.
    issue("abstract-packet", &["reject", "pack"]),
    // An aggregate's member of an array type, which the schema allows
    // and MemberType's documentation says is "not supported"
    // (contradictory 77): refused, as tcs-xtce 0 did, or laid out packed,
    // as any member, which --match-implementation aggregate-array:yamcs
    // gives too.
    issue("aggregate-array", &["reject", "allow"]),
    was(
        "alarm-bounds",
        &["reject", "bound-in-alarm", "bound-normal"],
        &["bound-in-alarm"],
    ),
    // Whether a run of samples that minViolations or minConformance
    // counts carries across a change of context (contradictory 83):
    // refused where the readings may differ, or one count per parameter,
    // shared by every alarm definition, as tcs-xtce 0 kept it.
    was(
        "alarm-context-count",
        &["reject", "one-count"],
        &["one-count"],
    ),
    was(
        "alarm-disabled",
        &["reject", "chosen", "reached"],
        &["chosen"],
    ),
    // An alarm with ranges of more than one kind, or with ranges, labels or
    // patterns and also AlarmConditions or a CustomAlarm (undefined 41):
    // refused, or the most severe level any of them gives, as tcs-xtce 0
    // read it.
    was("alarm-kinds", &["reject", "most-severe"], &["most-severe"]),
    // An alarm with minViolations or minConformance above 1 that can raise
    // more than one level (undefined 44): refused, or each sample in alarm
    // setting the level at once once it is raised, up or down, as
    // tcs-xtce 0 read it.
    was(
        "alarm-level-change",
        &["reject", "immediate"],
        &["immediate"],
    ),
    // Whether a string alarm's matchPattern matches the whole string or
    // a part of it (undefined 40): refused where the two differ, or the
    // whole, as tcs-xtce 0 read it, or a part.
    was("alarm-match", &["reject", "whole", "search"], &["whole"]),
    was(
        "alarm-nesting",
        &["reject", "most-severe"],
        &["most-severe"],
    ),
    // An alarm of a value in an array that reads an element of that array
    // by index (undefined 82): refused, the only reading.
    issue("alarm-own-array", &["reject"]),
    // A string alarm's matchPattern outside the syntax tcs-xtce reads
    // (undefined 40): refused, the only reading so far.
    issue("alarm-pattern", &["reject"]),
    was("algorithm-names", &["reject", "share"], &["share"]),
    // The value of an algorithm's output of other than a float type
    // (undefined 48): refused, the double the algorithm computes, as
    // tcs-xtce 0 gave it, or a value of the output parameter's type.
    was(
        "algorithm-output",
        &["reject", "double", "typed"],
        &["double"],
    ),
    // Whether the value an algorithm computes is its output parameter's
    // raw or engineering value, where the two differ: a calibrated
    // integer or float, or, under algorithm-output:typed, an enumeration
    // (undefined 100). Refused; the engineering value, as tcs-xtce 0
    // gave it, an enumeration then refused, as no number is a label; or
    // the raw value, its calibrator giving the engineering value.
    was(
        "algorithm-output-value",
        &["reject", "engineering", "raw"],
        &["engineering"],
    ),
    issue("algorithm-scope", &["reject", "mission", "space-system"]),
    issue("alias-refs", &["reject", "namespace"]),
    was(
        "argument-calibrated",
        &["reject", "as-parameter", "flag-inverted"],
        &["as-parameter"],
    ),
    // An argument a concrete meta-command sends that has no initialValue and
    // that no assignment fixes (undefined 37): refused, or sent as zero (or
    // empty), as tcs-xtce 0's generated code read it; its run-time codec
    // refused to pack it, which the pin tcsxtce-0 still does. A
    // runtime-error reading, which needs a record of which values were
    // set, is planned.
    was("argument-no-value", &["reject", "zero"], &["zero"]),
    // Which dimension of an array of more than one varies fastest
    // (contradictory 50): refused, or the last, as the schema says and
    // tcs-xtce 0 read it, or the first, as the Element Description allows
    // by agreement.
    was(
        "array-order",
        &["reject", "row-major", "column-major"],
        &["row-major"],
    ),
    // A BaseMetaCommand with no ArgumentAssignmentList (contradictory 24):
    // refused, or taken, the list being optional, as tcs-xtce 0 read it.
    was("base-assignments", &["reject", "optional"], &["optional"]),
    was(
        "base-type-merge",
        &["reject", "table-rules", "replace-or-merge"],
        &["table-rules"],
    ),
    // BCD and packed BCD whose size isn't whole 4-bit groups (undefined
    // 11): refused, the only reading so far.
    issue("bcd-bits", &["reject"]),
    // The layout of BCD and packed BCD (undefined 11): every one
    // refused, as no document lays out either; or a size of 4-bit groups,
    // packed BCD a digit in each and BCD one in the low 4 bits of each
    // byte, after one in the first 4 bits where the size isn't whole
    // bytes. tcs-xtce 0 read whole bytes so, and refused other sizes,
    // which tcsxtce-0 still does.
    was("bcd-size", &["reject", "nibbles"], &["nibbles"]),
    // Binary data of a fixed size that isn't whole bytes (undefined 5):
    // refused, or held right-aligned, as tcs-xtce 0 read it.
    was(
        "binary-partial",
        &["reject", "right-aligned"],
        &["right-aligned"],
    ),
    // How many bits binary data of a fixed size that isn't whole bytes
    // occupies (incomplete 6): refused where the readings differ, its
    // SizeInBits exactly, the next entry following at once, as tcs-xtce 0
    // read it, or its SizeInBits rounded up to whole bytes, the bits
    // after the value's padding.
    was(
        "binary-span",
        &["reject", "exact-bits", "whole-bytes"],
        &["exact-bits"],
    ),
    // What bitOrder leastSignificantBitFirst reverses in a value of more
    // than a byte that is whole bytes (ambiguous 2): refused where the
    // readings differ, the bits within each byte, as tcs-xtce 0 read it,
    // or the whole value's bits.
    was(
        "bit-order-scope",
        &["reject", "per-byte", "whole-value"],
        &["per-byte"],
    ),
    // A BlockMetaCommand with the name of a meta-command in its SpaceSystem
    // (ambiguous 19): refused, or the names kept apart, a reference then
    // meaning the meta-command.
    issue("block-names", &["reject", "separate"]),
    // A BlockMetaCommand's step that names another BlockMetaCommand
    // (undefined 60): refused, or the step replaced by that block's
    // steps.
    issue("block-nesting", &["reject", "expand"]),
    // A BlockMetaCommand's step that names an abstract meta-command
    // (undefined 60): refused, the only reading, as an abstract
    // meta-command isn't instantiated.
    issue("block-step-abstract", &["reject"]),
    // A BlockMetaCommand's step that gives a value to an argument an
    // ArgumentAssignment fixes (undefined 60): refused, or the step's
    // value taking its place.
    issue("block-step-override", &["reject", "step"]),
    // Where a BlockMetaCommand's step's argument values come from
    // (undefined 60): refused where the step leaves one to an
    // ArgumentAssignment or an initialValue; taken from any of them, as
    // tcs-xtce 0 read it; or from the step only.
    was(
        "block-step-values",
        &["reject", "any-source", "step-only"],
        &["any-source"],
    ),
    was(
        "boolean-strings",
        &["reject", "capitalized", "lowercase"],
        &["capitalized"],
    ),
    // A boolean's engineering value (ambiguous 22): every boolean type
    // refused, true or false, as tcs-xtce 0 read it, or the text of its
    // oneStringValue or zeroStringValue.
    was(
        "boolean-value",
        &["reject", "boolean", "string"],
        &["boolean"],
    ),
    // A boolean value written in a document (ambiguous 8): refused where
    // it is an xs:boolean and not one of the type's strings, or the other
    // way round, or the two give it different values; or either form
    // taken, as tcs-xtce 0 read it.
    was("boolean-values", &["reject", "either"], &["either"]),
    // How long a month and a year are, in a time's units or an
    // xs:duration (incomplete 4): refused, or the Gregorian calendar's
    // mean month and year, as tcs-xtce 0 read them.
    was("calendar-units", &["reject", "mean"], &["mean"]),
    was(
        "calibrated-rounding",
        &["reject", "half-up", "half-away", "half-even", "toward-zero"],
        &["half-up"],
    ),
    // A MathOperationCalibrator's ParameterInstanceRefOperand naming the
    // calibrated value of the parameter it calibrates (ambiguous 23):
    // refused, or refused as a loop, the value the calibrator computes.
    // The value it computed for the packet before is reasonable too, but
    // would need values kept from packet to packet: it costs too much.
    issue("calibrated-self", &["reject", "circular"]),
    was(
        "calibration-precision",
        &["reject", "libm", "correctly-rounded"],
        &["libm"],
    ),
    // A MathOperationCalibrator's ThisParameterOperand (ambiguous 5):
    // refused, or the raw value, the calibrator's input, as tcs-xtce 0
    // read it; the calibrated value would be circular.
    was("calibrator-this", &["reject", "raw"], &["raw"]),
    // A change per second's spanOfInterestInSamples (contradictory 71):
    // refused, or waited for, as the schema says and tcs-xtce 0 read it.
    // The Element Description's reading, which ignores it, needs
    // spanOfInterestInSeconds, which tcs-xtce doesn't implement.
    was("change-rate-span", &["reject", "samples"], &["samples"]),
    // ChangePerSecondAlarmRanges on a time held as text (undefined
    // 19): refused, the only reading.
    issue("change-rate-text", &["reject"]),
    // Whether a ChangeAlarmRanges compares the signed change or its
    // absolute value (contradictory 27): refused unless every range is
    // symmetric about zero, the signed change, as tcs-xtce 0 read it, or
    // the absolute value.
    was(
        "change-sign",
        &["reject", "signed", "absolute"],
        &["signed"],
    ),
    // A character set's own byte order against byteOrder, written or
    // the schema's default (contradictory 1): refused, the character
    // set's, as tcs-xtce 0 read it, byteOrder's, or a written byteOrder's
    // and otherwise the character set's.
    was(
        "charset-byte-order",
        &["reject", "charset-wins", "attribute-wins", "written-wins"],
        &["charset-wins"],
    ),
    // A check on a field in a transformed container whose size varies
    // that covers bytes after the container (undefined 32): refused, the
    // only reading so far.
    issue("check-after-transform", &["reject"]),
    // A criterion on a checksum field (undefined 31): refused, or read on
    // the value the check computes, once the checks are verified or
    // written.
    issue("check-criteria", &["reject", "computed"]),
    // A checksum field that isn't an uncalibrated unsigned binary integer
    // in whole bytes, most significant bit first (undefined 75): refused,
    // or the check held in the field's raw bits.
    issue("check-field", &["reject", "raw-bits"]),
    // A check from outside a transformed container, on a field inside it,
    // that covers the container's bytes (undefined 74): refused, the only
    // reading so far.
    issue("check-into-transform", &["reject"]),
    was("check-size", &["reject", "low-bits"], &["low-bits"]),
    // Where an error check's bits stop (undefined 25): refused where
    // bits may follow its field in what it covers, or, from the end,
    // where the field isn't its last bitsFromReference bits; to the
    // container's end, leaving the field out, as the Green Book's parity;
    // or up to the field, as tcs-xtce 0 read it.
    was(
        "check-span",
        &["reject", "exclude-field", "to-field"],
        &["to-field"],
    ),
    // A checksum field as an input of a transform algorithm or checksum
    // (undefined 88): refused, or the value received, with encoding
    // refused at run time.
    issue("checksum-input", &["reject", "received"]),
    // Transform algorithms or ErrorDetectCorrect in a base container of a
    // container a command includes or extends (undefined 81): refused,
    // the only reading.
    issue("command-base-check-transform", &["reject"]),
    // A CommandContainer of a meta-command with a BaseMetaCommand that
    // extends a container other than its BaseMetaCommand's (contradictory
    // 80): refused, or the container it names taken as its only base.
    issue("command-base-other", &["reject", "named"]),
    // Which way the calibrator of an argument type, or of a parameter type
    // in a CommandMetaData, runs (contradictory 57):
    // refused unless it is its own inverse, from the raw value to the
    // engineering value, inverted to encode, as tcs-xtce 0 read it, or
    // from the engineering value to the raw value.
    was(
        "command-calibrator",
        &["reject", "invert", "direct"],
        &["invert"],
    ),
    was(
        "command-container-base",
        &["reject", "no-extend", "extend"],
        &["no-extend"],
    ),
    // A CommandContainerSet container that extends a meta-command's
    // CommandContainer (contradictory 23): refused, or that container's
    // argument entries taken as the command's that includes the
    // CommandContainerSet container, by name.
    issue("command-container-extend", &["reject", "own-arguments"]),
    // A RestrictionCriteria in commanding with a criterion other than an ==
    // comparison with a constant (undefined 38): refused, or the field
    // checked against it, as tcs-xtce 0 read it.
    was("command-criteria", &["reject", "checked"], &["checked"]),
    // A NextContainer in a CommandContainer's RestrictionCriteria
    // (contradictory 18): refused, the only reading.
    issue("command-next-container", &["reject"]),
    // A comparison of two values of different kinds (undefined 79):
    // refused, the only reading so far.
    issue("compare-kinds", &["reject"]),
    issue("compare-range", &["reject", "truncate"]),
    // A comparison of a whole array or aggregate (undefined 77): refused,
    // or == and != with a value written as a JSON initialValue is.
    issue("compare-whole", &["reject", "json-equal"]),
    // The operator ~ (contradictory 30), a "Bitwise not operation" whose
    // result "can only be 0 or 1": refused, or the 64-bit complement, as
    // tcs-xtce 0 read it, or a logical not, 1 for 0 and 0 otherwise.
    was(
        "complement",
        &["reject", "bitwise", "logical"],
        &["bitwise"],
    ),
    // A 1.1 or 1.2 container's own bit or byte order, which the documents
    // disagree on (contradictory 2): refused, or of no effect, each entry
    // using its own, as the Green Book says.
    issue("container-order", &["reject", "ignore"]),
    // Which bits of a container its ContainerSegmentRefEntry segments
    // hold when they add up to more than the container (ambiguous 20):
    // refused, the only resolution until it is decided how many bits of
    // the packet the segment left short takes.
    issue("container-segment-bits", &["reject"]),
    // Which of an alarm's contexts gives its level (contradictory 82):
    // refused where the readings may differ; the first whose criteria
    // hold, as tcs-xtce 0 read it; the most severe of all that hold; or
    // the first that raises a level, going on to the default.
    was(
        "context-alarms",
        &["reject", "first-active", "most-severe", "fall-through"],
        &["first-active"],
    ),
    // An encoding with context calibrators and no DefaultCalibrator, where
    // no context matches (undefined 94): refused unless the contexts
    // always match, the raw value as the engineering value, as tcs-xtce 0
    // read it, or the value refused.
    was(
        "context-no-match",
        &["reject", "raw", "runtime-error"],
        &["raw"],
    ),
    was(
        "crc-direction",
        &["reject", "cancel", "reflect-once", "direction-wins"],
        &["cancel"],
    ),
    // Which of the containers derived from one, or the meta-commands
    // derived from one, a packet is when the criteria of more than one
    // hold (undefined 24 and 36): refused where the criteria of two
    // aren't known to exclude each other; the first in document order;
    // a decoding error when they both hold; or the one reached through
    // the most derivations, each tried with its own entries decoded.
    was(
        "derived-match",
        &["reject", "first", "runtime-error", "most-derived"],
        &["first"],
    ),
    // A finite number in a document too large for a double, such as
    // 1E400 (undefined 99): refused, or read as an infinity of its sign,
    // as XML Schema 1.1 and IEEE 754's overflow do and tcs-xtce 0 read it.
    was("double-overflow", &["reject", "infinity"], &["infinity"]),
    // A ContainerRefEntry to an abstract container others derive from
    // (contradictory 22): refused, or the abstract container's entries
    // and the first derived container in document order whose criteria
    // hold, or every derived container whose criteria hold, laid over one
    // another; the abstract container alone where none does.
    issue("dynamic-match", &["reject", "first", "overlay"]),
    // An XTCE 1.2 ContextAlarm that defines no alarm, in a type whose
    // DefaultAlarm defines one, which 1.3 reads as no alarm where its
    // context matches and 1.2 doesn't say of (see docs/xtce-version-
    // differences.rst, 1213-141, 1213-148 and 1213-157): refused, no alarm,
    // or the DefaultAlarm's.
    issue(
        "empty-context-alarm",
        &["reject", "no-alarm", "default-alarm"],
    ),
    // A CRC, checksum or XOR ErrorDetectCorrect in a data encoding
    // (undefined 63): refused, the only reading.
    issue("encoding-check", &["reject"]),
    // A type with a data encoding of another kind, such as an integer
    // with a FloatDataEncoding (undefined 65): refused, the only reading.
    issue("encoding-kind", &["reject"]),
    // A Parity ErrorDetectCorrect in a data encoding (contradictory
    // 14): refused, the only reading.
    issue("encoding-parity", &["reject"]),
    issue("end-not-last", &["reject", "fit"]),
    issue("end-self-sized", &["reject", "after-previous"]),
    issue("end-unsized-container", &["reject", "packet-end"]),
    // A calibrator on an enumerated or boolean type (undefined 16):
    // refused, the only reading.
    issue("enum-calibrator", &["reject"]),
    was(
        "enum-number",
        &["reject", "label-first", "label", "value-first"],
        &["label-first"],
    ),
    issue("enum-order", &["reject", "first-value"]),
    issue("enum-overlap", &["reject", "first"]),
    // A value a program gives, when encoding, for an entry whose
    // IncludeCondition doesn't hold, so that the entry is left out of the
    // packet (undefined 97): refused at run time, or dropped. No reject:
    // only a value the program gives relies on the point, never the
    // document, which nothing read can refuse without refusing every
    // IncludeCondition.
    issue("excluded-value", &["runtime-error", "ignore"]),
    issue("external-algorithms", &["reject", "name"]),
    // Whether decoding checks a FixedValueEntry (undefined 10): refused,
    // or not checked, as tcs-xtce 0 read it, or a packet whose bits
    // differ from the value refused with InvalidValue.
    was(
        "fixed-value-check",
        &["reject", "ignore", "check"],
        &["ignore"],
    ),
    was(
        "fixed-value-short",
        &["reject", "zero-extend"],
        &["zero-extend"],
    ),
    was(
        "float-compare",
        &["reject", "double", "encoded"],
        &["double"],
    ),
    // A float format's size that no XTCE document lays out, such as a
    // 16-bit MILSTD_1750A (contradictory 6): refused, the only reading.
    issue("float-format-size", &["reject"]),
    // A finite value too large for an IEEE 754 encoding narrower than a
    // double (undefined 98): refused at run time, when it is encoded, as
    // out of range, or held as an infinity, as IEEE 754 rounds it and
    // tcs-xtce 0 encoded it. No document is refused, as any such encoding
    // may meet such a value.
    was(
        "float-overflow",
        &["reject", "ieee-overflow"],
        &["ieee-overflow"],
    ),
    // A float size the 1.3 schema says is only valid for other formats,
    // such as a 16-bit TI or a 128-bit IBM float (contradictory 6):
    // refused, or taken as the Green Book, which lists every size for
    // every format, allows.
    issue("float-size", &["reject", "any-listed-size"]),
    // A CommandContainer of a meta-command without a BaseMetaCommand that
    // extends another meta-command's CommandContainer (undefined 73):
    // refused, or its arguments taken as the extending meta-command's.
    issue("foreign-command-container", &["reject", "own-arguments"]),
    // A criterion or IncludeCondition on a value the packet decodes after
    // it (contradictory 79): refused; or, for a derived container's
    // criteria on its own entries (contradictory 17) only, those entries
    // decoded first and the criteria tested then. An IncludeCondition,
    // an IndirectParameterRefEntry and a lookup's criteria are refused
    // under both.
    issue("forward-condition", &["reject", "decode-then-test"]),
    // An input of a checksum's, transform's, inversion's or stream's
    // algorithm, or a MathOperationCalibrator's operand, decoded after the
    // algorithm or calibrator runs (undefined 85): refused, the only
    // reading, as it has no value yet.
    issue("hook-input-order", &["reject"]),
    was(
        "included-assignment",
        &["reject", "checked", "fixed"],
        &["checked"],
    ),
    // A boolean that chooses an IndirectParameterRefEntry (undefined 33):
    // refused, or its oneStringValue or zeroStringValue as the name.
    issue("indirect-boolean", &["reject", "string"]),
    // An IndirectParameterRefEntry that chooses a checksum field
    // (undefined 76): refused, the only reading so far.
    issue("indirect-checksum", &["reject"]),
    // A SizeInBits on a concrete container that others derive from
    // (ambiguous 9): refused, or one size its packet and theirs share.
    issue("inherited-size", &["reject", "shared"]),
    // An array initialValue whose count another value gives (undefined
    // 62): refused, or cut or filled out to the count that value has when
    // the initial values are set, or kept whole where encoding computes
    // the count.
    issue("initial-array-count", &["reject", "current"]),
    // A binary initialValue shorter than its size (incomplete 2): refused,
    // or padded with zeros at the front.
    issue("initial-binary-short", &["reject", "pad"]),
    // A binary initialValue whose size another value gives (incomplete
    // 1): refused, or fitted to the size that value has when the initial
    // values are set, or kept whole where encoding computes the size.
    issue("initial-binary-size", &["reject", "current"]),
    // A ParameterInstanceRef's negative instance (undefined 90): refused,
    // or an earlier value of the parameter in the same packet, as tcs-xtce
    // 0 read it. A history of values across packets is planned.
    was("instance-past", &["reject", "in-packet"], &["in-packet"]),
    was(
        "instance-zero",
        &["reject", "last", "first-in-packet"],
        &["last"],
    ),
    // An integer constant with a 0x, 0o or 0b prefix (contradictory 46),
    // which XTCE 1.1 and 1.2 allow and XTCE 1.3, "base 10 form", doesn't:
    // refused, or read in the prefix's base, as tcs-xtce 0 read it.
    was("integer-prefix", &["reject", "prefixed"], &["prefixed"]),
    // Which SpaceSystem an inherited Interlock without scopeToSpaceSystem
    // holds back (undefined 58): refused where the base is in another
    // SpaceSystem, or the base's or the derived command's.
    issue("interlock-scope", &["reject", "defining", "issuing"]),
    // How the JSON initialValue of an array of several dimensions is
    // laid out (ambiguous 18): refused, or arrays inside arrays, the
    // first dimension outermost, as Yamcs reads it.
    issue("json-dimensions", &["reject", "nested"]),
    // A form of an array's or an aggregate's JSON initialValue that Yamcs
    // reads and the strict reading refuses (undefined 53): a boolean as
    // one of its type's strings, a number spelling an enumeration's
    // label, or an array of another size than its type's. Refused as
    // unsupported, or as invalid by the strict reading, tcs-xtce 0's;
    // --match-implementation json-initial:yamcs reads them.
    was("json-initial", &["reject", "strict"], &["strict"]),
    // lastEntryForThisArrayInstance="true" on a command's array entry
    // (undefined 68), which the schema gives no meaning: refused.
    issue("last-array-entry", &["reject"]),
    // A message whose container has a BaseContainer (contradictory 60):
    // refused where the readings differ, or with the base's entries, as
    // tcs-xtce 0 read it.
    was(
        "message-container",
        &["reject", "with-base"],
        &["with-base"],
    ),
    // What a MetaCommandRef imports (undefined 61): refused where the
    // meta-command's references would name something else from the
    // referring SpaceSystem, or a second name for the meta-command,
    // compiled once where it is defined, as tcs-xtce 0 read it.
    was("meta-command-ref", &["reject", "alias"], &["alias"]),
    was(
        "min-conformance",
        &["reject", "one", "min-violations"],
        &["one"],
    ),
    // Fields of different bitOrder that may share a byte (undefined 2):
    // refused, or the byte's bits numbered one way for all of them, as
    // tcs-xtce 0 read it.
    was(
        "mixed-bit-order",
        &["reject", "share-octet"],
        &["share-octet"],
    ),
    // The sign of the operator %'s result (contradictory 30): refused
    // where the operands may be of different signs, or floored, taking
    // the divisor's, as tcs-xtce 0 read it, or truncated, as C's fmod.
    was(
        "modulo-sign",
        &["reject", "floored", "truncated"],
        &["floored"],
    ),
    was(
        "multi-range-outside",
        &[
            "reject", "watch", "warning", "distress", "critical", "severe",
        ],
        &["watch"],
    ),
    // Which characters a name may hold (contradictory 32): refused where
    // the schema allows one the specification's text doesn't, or the
    // schema's NameType, as tcs-xtce 0 read it.
    was(
        "name-characters",
        &["reject", "permissive"],
        &["permissive"],
    ),
    was("name-scope", &["reject", "upward", "local"], &["upward"]),
    issue("negative-size", &["reject", "rest-of-packet"]),
    // A nextEntry location for an entry whose size only decoding it tells
    // (undefined 55): refused, or read after the entry before it.
    issue("next-self-sized", &["reject", "after-previous"]),
    // A type without a data encoding that a packet lays out
    // (incomplete 3): refused, the only reading.
    issue("no-encoding", &["reject"]),
    // A container that isn't abstract and that another derives from,
    // whose criteria may match a packet too (ambiguous 24): refused; the
    // derived container, as tcs-xtce 0 took it; the base, decoding going
    // no further down; or both, the derived container that also is its
    // concrete bases.
    was(
        "non-abstract-base",
        &["reject", "derived", "base", "both"],
        &["derived"],
    ),
    // An integer or float type held as a string (undefined 19): refused,
    // or text in the lexical forms of xs:integer and xs:double.
    issue("number-text", &["reject", "decimal-text"]),
    // An xs:dateTime value of a time whose ReferenceTime is an OffsetFrom
    // (undefined 15): refused, the only reading so far.
    issue("offset-from-value", &["reject"]),
    // A MathOperation operand that is a string, binary data, an array
    // or an aggregate (undefined 56): refused, the only reading.
    issue("operand-kind", &["reject"]),
    // <, <=, > and >= on a boolean, a string or binary data (undefined
    // 78): refused, or in their natural orders.
    issue("order-kinds", &["reject", "natural"]),
    was(
        "overlap",
        &["reject", "overwrite", "runtime-error"],
        &["overwrite"],
    ),
    // A ParameterSet's ParameterRef, which includes a parameter defined
    // in another SpaceSystem (undefined 69): refused, or the parameter
    // found under its own name in the ParameterRef's SpaceSystem too.
    issue("parameter-set-ref", &["reject", "alias"]),
    // How a meta-command's parameters to set combine with its base's
    // (contradictory 75): refused where both give some, or as the
    // specification or the Element Description says.
    issue(
        "parameter-to-set-inheritance",
        &["reject", "base-first-all", "own-first-replace"],
    ),
    // A leastSignificantBitFirst value of more than a byte that isn't
    // whole bytes (undefined 3): refused, its bits sent least significant
    // first as one string, or groups of 8 bits from its start, each
    // least significant bit first, ordered as byteOrder says.
    issue(
        "partial-bit-order",
        &["reject", "whole-value", "octet-groups"],
    ),
    // Binary data of more than a byte that isn't whole bytes, with
    // bitOrder leastSignificantBitFirst (undefined 3): refused, the only
    // reading.
    issue("partial-bit-order-binary", &["reject"]),
    // A leastSignificantByteFirst value of more than a byte that isn't
    // whole bytes (undefined 3): refused, read as space_packet_parser does,
    // its bits padded to whole bytes at the most significant end and the
    // bytes reversed, or filling each octet from its least significant bit,
    // as C bit fields are on a little-endian machine.
    issue(
        "partial-byte-order",
        &["reject", "padded-bytes-reversed", "lsb-first-fill"],
    ),
    // A relative path not found from the SpaceSystem its reference is in
    // (undefined 91): refused where it is found from an enclosing one,
    // naming only what it points to, as tcs-xtce 0 read it and the Element
    // Description says, or looked for from each enclosing SpaceSystem in
    // turn, as Yamcs does.
    was("path-scope", &["reject", "exact", "upward"], &["exact"]),
    // An Interlock's verificationProgressPercentage with a stage other than
    // queued or executing (contradictory 67): refused, or taken with a
    // warning, as tcs-xtce 0 read it.
    was("progress-stage", &["reject", "as-given"], &["as-given"]),
    was("range-form", &["reject", "outside", "inside"], &["outside"]),
    // A comparison of the raw value of a number held as text
    // (undefined 19): refused, or the raw value read as the number.
    issue("raw-text", &["reject", "number"]),
    was(
        "repeat-count",
        &["reject", "count-all", "count-extra"],
        &["count-all"],
    ),
    // A repeated parameter's or argument's initialValue (undefined 64):
    // refused, or every copy starting with it.
    issue("repeat-initial", &["reject", "each"]),
    // A check in a repeated container (undefined 31): refused, or each
    // copy's check covering that copy.
    issue("repeated-check", &["reject", "each-copy"]),
    // A RepeatEntry on a checksum field (undefined 31): refused, the only
    // reading so far.
    issue("repeated-check-field", &["reject"]),
    // A string type's restrictionPattern (undefined 18): refused, or the
    // string alarms' pattern syntax matching the whole string or a part.
    issue("restriction-pattern", &["reject", "whole", "search"]),
    was(
        "segment-order",
        &["reject", "msb-first", "lsb-first"],
        &["msb-first"],
    ),
    // Which parts of a value the repeats of a segment entry with an order
    // attribute are (undefined 87): refused, or numbered up from the
    // order, as tcs-xtce 0 read it, or all at the order, in packet order.
    was(
        "segment-repeat-order",
        &["reject", "count-up", "same"],
        &["count-up"],
    ),
    // A checksum field split into ParameterSegmentRefEntry segments
    // (undefined 83): refused, or its bits end at the first segment.
    issue("segmented-check", &["reject", "first-segment"]),
    // An unqualified SpaceSystem reference that only the name of a
    // SpaceSystem the search looks in itself matches (undefined 86):
    // refused as unsupported, or that SpaceSystem, counted as a node of
    // the tree searched. tcs-xtce 0 left it unresolved, an issue in the
    // document, which the pin tcsxtce-0 still gives.
    issue("self-name", &["reject", "includes-self"]),
    // A meta-command whose base gives transmission constraints, an Interlock
    // or alarm suspensions (undefined 57): refused; inherited as the
    // Element Description's Table 4-20 says, its own constraints first, as
    // tcs-xtce 0 read it; or so, but with its base's constraints first, as
    // the schema says.
    was(
        "sending-inheritance",
        &["reject", "inherit", "base-first"],
        &["inherit"],
    ),
    // A VariableFrameStream's flag of fewer than 2 bits (undefined 29):
    // refused, the only reading.
    issue("short-flag", &["reject"]),
    // A 1-bit signed integer (undefined 21): refused, a two's complement
    // one as 0 or -1, or each encoding's own arithmetic.
    issue("signed-one-bit", &["reject", "twos", "arithmetic"]),
    // Whether a base meta-command's DefaultSignificance adds to a derived
    // one's (contradictory 74): refused where more than one is on the
    // chain of bases, or the nearest overriding the others, as the
    // Element Description's Table 4-20 says and tcs-xtce 0's
    // default_significance read it, or every one holding, as the
    // specification's text may mean. Every significance on the chain is
    // reported under each.
    was(
        "significance-inheritance",
        &["reject", "override", "additive"],
        &["override"],
    ),
    // A size or count from a value with an IncludeCondition (undefined
    // 72): refused, or decoding and encoding failing with Missing when the
    // value is absent.
    issue("size-absent", &["reject", "runtime-error"]),
    issue("size-range", &["reject", "characters"]),
    // Whether a string's byteOrder lays out its size tag (undefined 4):
    // refused for a tag of more than a byte with leastSignificantByteFirst,
    // or most significant byte first whatever byteOrder says, as tcs-xtce
    // 0 read it, or as byteOrder says.
    was(
        "size-tag-byte-order",
        &["reject", "most-significant-first", "as-declared"],
        &["most-significant-first"],
    ),
    // What a string's size tag counts (undefined 12): refused in any
    // character set, as the readings give different tags in each; the
    // string's bytes, as tcs-xtce 0 read it; its bits; or its characters,
    // a byte order mark not among them.
    was(
        "size-tag-unit",
        &["reject", "bytes", "bits", "characters"],
        &["bytes"],
    ),
    // A size or count from a value that isn't an integer (undefined 71):
    // refused, or taken when it is a whole number, decoding and encoding
    // failing with BadSize otherwise.
    issue("size-value", &["reject", "whole-number"]),
    // Which SpaceSystem an inherited Significance without
    // spaceSystemAtRisk puts at risk (undefined 54): refused where the
    // base is in another SpaceSystem, or the base's or the derived
    // command's.
    issue("space-system-at-risk", &["reject", "defining", "issuing"]),
    // A spline calibrator's extrapolate="true" (incomplete 8): refused
    // where a segment at an end isn't flat, the end segment's
    // interpolation extended past the points at both ends, as tcs-xtce 0
    // read it, or the nearer end point's calibrated value.
    was(
        "spline-extrapolate",
        &["reject", "end-segment", "clamp"],
        &["end-segment"],
    ),
    // A spline calibrator's order above 1, or points' orders that differ
    // (ambiguous 6): refused, or each segment drawn through the point it
    // starts at and those after it, as tcs-xtce 0 read it.
    was("spline-order", &["reject", "per-segment"], &["per-segment"]),
    // A raw value outside the points of a spline calibrator whose
    // extrapolate is false (undefined 96): refused at run time, in
    // decoding and encoding, or the nearer end point's calibrated value.
    // No reject: only a value outside relies on the point.
    issue("spline-outside", &["runtime-error", "clamp"]),
    // An array type's Dimension whose StartingIndex isn't 0 (ambiguous
    // 7): refused, or an offset into the array, the dimension holding
    // EndingIndex - StartingIndex + 1 elements, as tcs-xtce 0 read it.
    was("starting-index", &["reject", "offset"], &["offset"]),
    // A stream fed from two places (undefined 84): refused, the only
    // reading, as nothing says how their bytes would combine.
    issue("stream-sources", &["reject"]),
    // A string or binary encoding with bitOrder leastSignificantBitFirst
    // (undefined 4): refused, or each byte's bits reversed, the size
    // tag's as an integer, as tcs-xtce 0 read it.
    was("string-bit-order", &["reject", "per-byte"], &["per-byte"]),
    issue("string-escapes", &["reject", "full-escapes"]),
    // A fixed-size string with neither a TerminationChar nor a LeadingSize
    // (contradictory 73): refused; its whole field, zero bytes too, the
    // encoding of a value that doesn't fill it refused; or ended at its
    // first NUL character, a zero code unit of its character set, a
    // shorter value written followed by one and zeros. tcs-xtce 0 decoded
    // the whole field but wrote a shorter value followed by zeros;
    // tcsxtce-0 gives keep-padding, which decodes as it did.
    was(
        "string-fixed-padding",
        &["reject", "keep-padding", "strip-nul"],
        &["keep-padding"],
    ),
    // Whether a string's sizes count its size tag or terminator
    // (undefined 12): refused where a string has either; counted inside
    // its fixed size, maxSizeInBits and the size another value gives, as
    // tcs-xtce 0 read it; or counted apart, those sizes counting the
    // characters alone, the size tag just before them and the terminator
    // just after them.
    was(
        "string-size-includes",
        &["reject", "counted-in", "counted-apart"],
        &["counted-in"],
    ),
    was(
        "string-sizes",
        &["reject", "tag-or-terminator"],
        &["tag-or-terminator"],
    ),
    // The initialValue of an array entry that holds part of the array
    // (undefined 66): refused, or the elements at the part's indices.
    issue("subset-initial", &["reject", "indices"]),
    // How a fixed frame stream's Verify and Check states go to Lock
    // (ambiguous 10): refused where checkToLockGoodFrames is above 1 or
    // verifyToLockGoodFrames above 0; or, as tcs-xtce 0 read it, that
    // many good markers in a row, Search's counting toward Verify's, a
    // miss in Verify or Check going back to Search.
    was("sync-check", &["reject", "consecutive"], &["consecutive"]),
    // A reference path with a step that is a SpaceSystem's alias rather
    // than its name (undefined 70), which XTCE doesn't say a path may
    // use: refused as unsupported, as tcs-xtce 0 did, or, as the Green
    // Book's note says aliases are not visible to references, naming
    // nothing, so unresolved.
    issue("system-alias-path", &["reject", "not-visible"]),
    // A container reference or BaseContainer in telemetry that names a
    // meta-command's CommandContainer (contradictory 23): refused, the
    // only reading so far.
    issue("telemetry-command-container", &["reject"]),
    // A time type without an Encoding (contradictory 12): refused as
    // unsupported where a packet lays it out, as tcs-xtce 0 did, or, as
    // the schema's annotation says, an issue in the document wherever it
    // is.
    issue("time-no-encoding", &["reject", "invalid"]),
    // What number an absolute time is as a MathOperation's operand
    // (undefined 56): refused, or its seconds since its own type's
    // reference time.
    issue("time-operand", &["reject", "type-epoch"]),
    // A time held as binary data whose transform algorithms give seconds,
    // with units, a scale or an offset (undefined 15): refused, or the
    // seconds scaled and offset after the transform.
    issue("time-scale-order", &["reject", "after-transform"]),
    // A time held as text, or as binary data without a transform, with
    // units, a scale or an offset (undefined 15 and 19): refused, the only
    // reading.
    issue("time-text-scale", &["reject"]),
    // A date and time without a time zone, for a time counted from a
    // TAI, J2000 or GPS epoch (undefined 17): refused, or read as UTC.
    issue("time-zone", &["reject", "utc"]),
    // Transformed binary data with bitOrder
    // leastSignificantBitFirst (undefined 30): refused, the only reading.
    issue("transform-bit-order", &["reject"]),
    // Transformed binary data that isn't whole bytes (undefined 30):
    // refused, the only reading.
    issue("transform-bits", &["reject"]),
    // An ErrorDetectCorrect check of a transformed container (undefined
    // 27): refused, or its bytes before the transform, as tcs-xtce 0
    // read it by default.
    was("transform-check", &["reject", "before"], &["before"]),
    // A transformed container whose SizeInBits isn't whole bytes, or an
    // included one without a SizeInBits (undefined 30): refused, the only
    // reading so far.
    issue("transform-size", &["reject"]),
    // Transformed data that may not start on a byte boundary (undefined
    // 30): refused, the only reading so far.
    issue("transform-start", &["reject"]),
    was(
        "unlisted-enum",
        &["reject", "runtime-error", "accept"],
        &["runtime-error"],
    ),
    was(
        "unused-bits",
        &["reject", "unchecked", "must-be-zero"],
        &["unchecked"],
    ),
    was(
        "utf-byte-order",
        &["reject", "follow-byte-order", "always-big-endian"],
        &["follow-byte-order"],
    ),
    // XTCE 1.1 CustomAlgorithms whose priorities differ, where 1.1 doesn't
    // say whether a smaller or a larger number runs first (see docs/xtce-
    // version-differences.rst, 1112-026): refused, or the lowest number
    // first, as 1.2 and 1.3 are commonly read.
    issue("v11-algorithm-order", &["reject", "lowest-number-first"]),
    // An XTCE 1.1 CustomAlgorithm's priority outside 32 signed bits, which
    // 1.2 and 1.3 can't hold (see docs/xtce-version-differences.rst,
    // 1112-025): refused, the only reading.
    issue("v11-algorithm-priority", &["reject"]),
    // An XTCE 1.1 MetaCommand's ArgumentAssignment, which 1.1 doesn't say
    // is a raw or a calibrated value (see docs/xtce-version-differences.rst,
    // 1112-465): refused, or the calibrated value, as 1.2 says; the raw
    // reading can't be written in 1.3 and isn't available yet.
    issue("v11-argument-value", &["reject", "engineering"]),
    // An XTCE 1.1 ArrayParameterType, which gives only its number of
    // dimensions, the sizes being at each entry (see docs/xtce-version-
    // differences.rst, 1112-613): refused, or the sizes the container
    // entries give where every entry agrees.
    issue("v11-array-sizes", &["reject", "sizes-from-entries"]),
    // An XTCE 1.1 derived container's entry placed from containerStart,
    // which 1.1 doesn't say counts from the start of the base's entries
    // (see docs/xtce-version-differences.rst, 1112-406): refused, or
    // counted from the start of the base's entries, as 1.2 says.
    issue("v11-base-location", &["reject", "from-base-start"]),
    // An XTCE 1.1 Significance's consequenceLevel, whose levels 1.2
    // replaced (see docs/xtce-version-differences.rst, 1112-513): refused,
    // or none read as normal and critical as critical, the others refused;
    // keeping 1.1's levels isn't available yet.
    issue("v11-consequence-level", &["reject", "map-names"]),
    // An XTCE 1.1 MetaCommand's ContextSignificanceList, which 1.1 gives no
    // order (see docs/xtce-version-differences.rst, 1112-506): refused, or
    // the first context that holds, ahead of DefaultSignificance.
    issue("v11-context-significance", &["reject", "first-match"]),
    // An XTCE 1.1 CRC, which gives only a polynomial (see docs/xtce-
    // version-differences.rst, 1112-094 to 1112-102): refused, or an
    // initial remainder of 0, no final XOR and no reflection.
    issue("v11-crc", &["reject", "plain-crc"]),
    // An XTCE 1.1 name that is empty, which 1.1's pattern allows and gives
    // no meaning (see docs/xtce-version-differences.rst, 1112-002):
    // refused, the only reading.
    issue("v11-empty-name", &["reject"]),
    // An XTCE 1.1 EnumerationAlarm's enumerationValue, which may be a label
    // or a raw value (see docs/xtce-version-differences.rst, 1112-667 and
    // 1112-668): refused, or read as either.
    issue("v11-enum-alarm", &["reject", "label", "raw-value"]),
    // An XTCE 1.1 EnumerationList giving one value twice, which 1.1 doesn't
    // forbid or say which label decodes (see docs/xtce-version-
    // differences.rst, 1112-307): refused; the first label's reading can't
    // be written in 1.3 and isn't available yet.
    issue("v11-enum-duplicate", &["reject"]),
    // An XTCE 1.1 FixedValueEntry with no sizeInBits, which 1.1 gives no
    // size (see docs/xtce-version-differences.rst, 1112-497): refused, or 4
    // bits for each hexadecimal digit of its binaryValue.
    issue("v11-fixed-size", &["reject", "hex-digits"]),
    // An XTCE 1.1 FixedValueEntry whose sizeInBits is 0 or less, which 1.1
    // gives no meaning (see docs/xtce-version-differences.rst, 1112-498):
    // refused, the only reading.
    issue("v11-fixed-size-range", &["reject"]),
    // An XTCE 1.1 MILSTD_1750A float of 64 or 128 bits, which has no layout
    // (see docs/xtce-version-differences.rst, 1112-148 and 1112-150):
    // refused, the only reading.
    issue("v11-float-size", &["reject"]),
    // An XTCE 1.1 LinearAdjustment with no slope, which 1.1 says is 0 (see
    // docs/xtce-version-differences.rst, 1112-137): refused, or 0 as 1.1
    // writes, or 1.
    issue("v11-linear-slope", &["reject", "literal-zero", "identity"]),
    // An XTCE 1.1 MathOperation's ^, y^x or %, whose operand order or
    // meaning 1.1 doesn't give (see docs/xtce-version-differences.rst,
    // 1112-069): refused, or as 1.2 gives them.
    issue("v11-math-operator", &["reject", "as-1.2"]),
    // An XTCE 1.1 RepeatEntry Offset's offsetSizeInBits other than 1, which
    // 1.1 never explains (see docs/xtce-version-differences.rst, 1112-412):
    // refused, the only reading.
    issue("v11-offset-size", &["reject"]),
    // An XTCE 1.1 PercentComplete FixedValue outside 0 to 100, which 1.1
    // gives no meaning (see docs/xtce-version-differences.rst, 1112-567
    // and 1112-568): refused, the only reading.
    issue("v11-percent-complete", &["reject"]),
    // An XTCE 1.1 Parameter, of which 1.1 doesn't say whether it keeps its
    // value across a reset (see docs/xtce-version-differences.rst,
    // 1112-592): refused, or it keeps it, or it doesn't.
    issue("v11-persistence", &["reject", "persist", "not-persist"]),
    // An XTCE 1.1 read-only Parameter, which 1.1 calls constant (see
    // docs/xtce-version-differences.rst, 1112-593): refused, or its data
    // source may still change it, as 1.2 says.
    issue("v11-read-only", &["reject", "not-settable"]),
    // An XTCE 1.1 StringAlarmList of more than one StringAlarm, which 1.1
    // gives no order (see docs/xtce-version-differences.rst, 1112-720):
    // refused, or the first that matches.
    issue("v11-string-alarm-order", &["reject", "first-match"]),
    // An XTCE 1.1 ThisParameterOperand with content, which 1.1 gives no
    // meaning (see docs/xtce-version-differences.rst, 1112-072): refused,
    // the only reading.
    issue("v11-this-operand", &["reject"]),
    // An XTCE 1.1 TimeAssociation's offset, a date where 1.2 has a number
    // of seconds (see docs/xtce-version-differences.rst, 1112-603):
    // refused, the only reading.
    issue("v11-time-offset", &["reject"]),
    // An XTCE 1.1 TriggerSet's triggerRate other than 1, which 1.1 says
    // limits firing "to a 1/rate basis" (see docs/xtce-version-
    // differences.rst, 1112-046 and 1112-049): refused, or at most that
    // many a second, 0 meaning no limit, as 1.2 says.
    issue("v11-trigger-rate", &["reject", "max-per-second"]),
    // An XTCE 1.1 OnParameterUpdateTrigger, which 1.1 fires when the
    // parameter changes (see docs/xtce-version-differences.rst, 1112-054):
    // refused, or on every update, as 1.2 says.
    issue("v11-update-trigger", &["reject", "on-every-update"]),
    // XTCE 1.1 UTF-16 string data, which 1.1 doesn't say starts with a byte
    // order mark (see docs/xtce-version-differences.rst, 1112-200 and
    // 1112-202): refused, or a mark required, as 1.2 says; a mark or big
    // endian can't be written in 1.3 and isn't available yet.
    issue("v11-utf16", &["reject", "mark-required"]),
    // An XTCE 1.1 MetaCommand giving Execution or Complete verifiers its
    // base does too, which 1.1 combines otherwise than 1.2 (see docs/xtce-
    // version-differences.rst, 1112-539): refused, or read as 1.1 does,
    // with verifier-inheritance:base-first-complete as well.
    issue(
        "v11-verifier-inheritance",
        &["reject", "base-first-complete"],
    ),
    // An XTCE 1.2 Argument's initialValue where its type is an
    // array or aggregate type, for which 1.2 lists no form (see docs/xtce-
    // version-differences.rst, 1213-093): refused, or read as 1.3's JSON.
    issue("v12-argument-initial-value", &["reject", "json"]),
    // An XTCE 1.2 argument reference that is a path, in an
    // ArgumentAssignment's argumentName or an ArgumentRefEntry's or
    // ArrayArgumentRefEntry's argumentRef, which 1.2 allows without saying
    // what a path to an argument names (see docs/xtce-version-
    // differences.rst, 1213-091 and 1213-094): refused, the only reading.
    issue("v12-argument-path", &["reject"]),
    // An XTCE 1.2 algorithm's Constant with no constantName, which 1.3
    // requires and 1.2 never says how an unnamed constant reaches the
    // algorithm (see docs/xtce-version-differences.rst, 1213-006): refused,
    // the only reading.
    issue("v12-constant-name", &["reject"]),
    // An XTCE 1.2 or 1.1 CRC with no bitsFromReference, to which neither
    // gives a default (see docs/xtce-version-differences.rst, 1213-022):
    // refused, or read as starting at the reference point itself, 1.3's
    // default of 0; one point for both versions (the user, 2026-12-17).
    issue("v12-crc-offset", &["reject", "zero-offset"]),
    // An XTCE 1.2 CRC with no width, which 1.3 requires and 1.2 gives no
    // rule for (see docs/xtce-version-differences.rst, 1213-029): refused,
    // or 8 bits for each byte of the polynomial, which is wrong for a width
    // that isn't a multiple of 8.
    issue("v12-crc-width", &["reject", "from-polynomial"]),
    // An XTCE 1.2 LinearAdjustment with no slope, to which 1.2 gives no
    // default (see docs/xtce-version-differences.rst, 1213-049): refused,
    // or read as slope 1, 1.3's default.
    issue("v12-linear-slope", &["reject", "slope-1"]),
    // An XTCE 1.2 DiscreteLookupList with no defaultValue, which 1.3
    // requires, and 1.2 doesn't say what happens when no lookup matches (see
    // docs/xtce-version-differences.rst, 1213-047): refused; the reading
    // that fails the decoding or encoding then can't be written in 1.3 and
    // isn't available yet.
    issue("v12-lookup-default", &["reject"]),
    // An XTCE 1.2 ServiceRef whose text names another service than its
    // serviceRef attribute, which 1.3 keeps alone (see docs/xtce-version-
    // differences.rst, 1213-175): refused, or the attribute's service, the
    // text dropped. A matching text, or an empty one (which only 1.1
    // allows), is read under both.
    issue("v12-service-ref", &["reject", "attribute-wins"]),
    // An XTCE 1.2 variable-size string with neither a LeadingSize nor a
    // TerminationChar, which 1.2 doesn't say how to end (see docs/xtce-
    // version-differences.rst, 1213-053): refused, or ended at a 00
    // terminator.
    issue("v12-variable-string", &["reject", "terminator-00"]),
    was(
        "valid-range",
        &["reject", "runtime-error", "accept"],
        &["runtime-error"],
    ),
    // Which value a calibrated type's ValidRange applies to
    // (contradictory 35): refused, or the calibrated value, as tcs-xtce 0
    // read it, or the raw value.
    was(
        "valid-range-domain",
        &["reject", "calibrated", "raw"],
        &["calibrated"],
    ),
    // How an argument type's ValidRangeSet inherits its base type's
    // (contradictory 81): refused where both have one, or replacing it,
    // as tcs-xtce 0 read it, put before it, or bounded by it.
    was(
        "valid-range-inheritance",
        &["reject", "intersect", "override", "prepend"],
        &["override"],
    ),
    // How a meta-command's Complete and Execution verifiers combine with
    // its base's (contradictory 66): refused where both give some of
    // one, or as the schema, the specification or the Green Book says.
    issue(
        "verifier-inheritance",
        &[
            "reject",
            "base-first-all",
            "base-first-complete",
            "own-first-complete",
        ],
    ),
    // A calibrated integer type of more than 64 bits (undefined 22):
    // refused, or calibrated in doubles and rounded to the type.
    issue("wide-calibration", &["reject", "double"]),
    // An xi:include in a SpaceSystem, which the Green Book (4.2.4-4.2.5)
    // and the 1.3 schema (line 172) make available without saying which
    // of XInclude's features apply (incomplete 5): refused, or XInclude
    // 1.0's parse="xml" of a local file. tcs-xtce 0 refused it as an
    // element the schema doesn't allow, which the pin tcsxtce-0 still
    // gives.
    issue("xinclude", &["reject", "xml"]),
];

/// The prefix of a resolution that pins an issue to a tcs-xtce version.
const PIN: &str = "tcsxtce-";

/// A departure from a clear statement of XTCE or the Element Description
/// that another implementation makes, which `--match-implementation`
/// copies on request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Departure {
    /// Its tag.
    pub tag: &'static str,
    /// The implementations that depart so, each with what it does: a
    /// tag may be given several implementations that do the same.
    pub implementations: &'static [(&'static str, &'static str)],
    /// The statement it departs from.
    pub statement: &'static str,
}

/// Each departure `--match-implementation` can copy, in the order the
/// manual lists them.
pub const DEPARTURES: [Departure; 10] = [
    Departure {
        tag: "element-namespace",
        implementations: &[("yamcs", "any")],
        statement: "every element is in XTCE 1.3's namespace",
    },
    Departure {
        tag: "bit-order",
        implementations: &[("yamcs", "ignore"), ("spp", "ignore")],
        statement: "every encoding's bitOrder says which bit is sent first",
    },
    Departure {
        tag: "partial-byte-order",
        implementations: &[("yamcs", "c-bit-field")],
        statement: "byteOrder orders a value's bytes, and bitOrder its bits",
    },
    Departure {
        tag: "utf-byte-order",
        implementations: &[("yamcs", "java"), ("spp", "none")],
        statement: "UTF-16 and UTF-32 are prepended with a byte order mark",
    },
    Departure {
        tag: "container-size",
        implementations: &[("yamcs", "unpadded")],
        statement: "a command container's SizeInBits forces its size",
    },
    Departure {
        tag: "system-parameters",
        implementations: &[("yamcs", "names")],
        statement: "a parameter reference names a parameter the documents \
                    define",
    },
    Departure {
        tag: "aggregate-array",
        implementations: &[("yamcs", "packed")],
        statement: "an aggregate's member is not an array, as MemberType \
                    says",
    },
    Departure {
        tag: "member-reference",
        implementations: &[("yamcs", "sibling")],
        statement: "a DynamicValue's reference names a parameter or an \
                    argument",
    },
    Departure {
        tag: "verifier-inheritance",
        implementations: &[("yamcs", "first-found")],
        statement: "a meta-command keeps all its Complete verifiers, and \
                    its own verifier of a stage that has one takes the \
                    place of its base's",
    },
    Departure {
        tag: "json-initial",
        implementations: &[("yamcs", "loose")],
        statement: "an array's or an aggregate's initialValue is in JSON \
                    syntax, whose booleans are true and false and whose \
                    numbers are not strings, and values must not exceed \
                    the characteristics of the type",
    },
];

/// The issues whose resolution does what a departure's implementation
/// does, so that `--resolve-open` and `--match-implementation` may both
/// give them: each the tag, the resolution and the implementation.
const AGREEING: [(&str, &str, &str); 1] =
    [("aggregate-array", "allow", "yamcs")];

/// Makes a `--match-implementation` error.
///
/// # Arguments
///
/// * `text` - What is wrong, and how to put it right.
///
/// # Returns
///
/// The error.
fn invalid_match(text: String) -> Error {
    Error::Invalid(format!("--match-implementation: {text}").into())
}

/// The major version of this tcs-xtce, the newest a pin may name.
///
/// # Returns
///
/// The major version.
fn running_major() -> u32 {
    env!("CARGO_PKG_VERSION_MAJOR")
        .parse()
        .expect("a numeric major version")
}

/// Makes a `--resolve-open` error.
///
/// # Arguments
///
/// * `text` - What is wrong, and how to put it right.
///
/// # Returns
///
/// The error.
fn invalid(text: String) -> Error {
    Error::Invalid(format!("--resolve-open: {text}").into())
}

/// Words the refusal of an issue's `reject` resolution.
///
/// # Arguments
///
/// * `tag`    - The issue's tag, one of [`ISSUES`].
/// * `where_` - What has the construct, for the message.
/// * `what`   - The construct, and why the readings differ on it.
///
/// # Returns
///
/// The message, naming the issue, its other resolutions and, where
/// tcs-xtce 0 read it otherwise, the pins that take that reading.
///
/// # Panics
///
/// If the issue is unknown.
pub fn rejection(tag: &str, where_: &str, what: &str) -> String {
    rejection_as(tag, where_, what, false)
}

/// Words the refusal of an issue's `reject` resolution where no
/// resolution of the issue reads the construct, as [`rejected_only`]
/// does: the message says tcs-xtce has no reading of it, and offers none.
///
/// # Arguments
///
/// * `tag`    - The issue's tag, one of [`ISSUES`].
/// * `where_` - What has the construct, for the message.
/// * `what`   - The construct, and why no reading is reasonable.
///
/// # Returns
///
/// The message, naming the issue.
///
/// # Panics
///
/// If the issue is unknown.
pub fn rejection_only(tag: &str, where_: &str, what: &str) -> String {
    worded(tag, where_, what, false, false)
}

/// Words the refusal of an issue's `reject` resolution, or of its
/// `tcsxtce-<major>` pin where the version it names refused the construct
/// too.
///
/// # Arguments
///
/// * `tag`    - The issue's tag, one of [`ISSUES`].
/// * `where_` - What has the construct, for the message.
/// * `what`   - The construct, and why the readings differ on it.
/// * `pinned` - Whether the issue's pin refuses it, rather than `reject`;
///              the pin is then not offered as what relaxes it.
///
/// # Returns
///
/// The message, naming the issue, its other resolutions and, where
/// tcs-xtce 0 read it otherwise and `pinned` is false, the pins that take
/// that reading.
///
/// # Panics
///
/// If the issue is unknown.
fn rejection_as(tag: &str, where_: &str, what: &str, pinned: bool) -> String {
    worded(tag, where_, what, pinned, true)
}

/// Words the refusal of an issue's `reject` resolution, as
/// [`rejection_as`] does, offering its other resolutions or not.
///
/// # Arguments
///
/// * `tag`    - The issue's tag, one of [`ISSUES`].
/// * `where_` - What has the construct, for the message.
/// * `what`   - The construct, and why the readings differ on it.
/// * `pinned` - Whether the issue's pin refuses it, rather than `reject`.
/// * `offer`  - Whether its other resolutions read the construct, and so
///              are offered; without, it is said to have no reading.
///
/// # Returns
///
/// The message.
///
/// # Panics
///
/// If the issue is unknown.
fn worded(
    tag: &str,
    where_: &str,
    what: &str,
    pinned: bool,
    offer: bool,
) -> String {
    let is = &ISSUES[Resolutions::index(tag)];
    let others: Vec<&str> = is
        .resolutions
        .iter()
        .copied()
        .filter(|r| offer && *r != "reject")
        .collect();
    let mut instead = match others.len() {
        0 => String::new(),
        1 => format!(", or give {tag} its other resolution, {}", others[0]),
        _ => format!(
            ", or give {tag} one of its other resolutions, {}",
            others.join(", ")
        ),
    };
    let old = is.versions.first().filter(|v| **v != "reject" && !pinned);
    if let Some(old) = old {
        let v = is.since;
        instead.push_str(&format!(
            "; or, for the reading tcs-xtce {v} took by default, {old}, \
             give {tag}:{PIN}{v} or all:{PIN}{v}"
        ));
    }
    let none = if others.is_empty() {
        " tcs-xtce has no reading of it, and"
    } else {
        ""
    };
    let by = if pinned {
        format!("{PIN}{} rejects it, as tcs-xtce {} did", is.since, is.since)
    } else {
        "reject rejects it".to_string()
    };
    format!(
        "{where_}: {what}. XTCE leaves how to read this open;{none} \
         --resolve-open {tag}:{by}: change the document{instead}"
    )
}

/// Words the refusal of a finite number too large for a double, which
/// `--resolve-open double-overflow:reject` gives (undefined 99).
///
/// # Arguments
///
/// * `where_` - What has the number, for the message.
/// * `text`   - The number, as written.
///
/// # Returns
///
/// The message, naming the number, where it is, the largest double and
/// the resolution that reads it as an infinity.
pub(crate) fn double_overflow(where_: &str, text: &str) -> String {
    rejection(
        "double-overflow",
        where_,
        &format!(
            "number {} is beyond {}, and XML Schema 1.0 doesn't say what \
             such a number is (undefined 99); write a smaller number, or \
             INF or -INF for an infinity",
            crate::pyfmt::repr(tcsxtce::numtext::xml_trim(text)),
            tcsxtce::numtext::DOUBLE_MAX_TEXT
        ),
    )
}

/// Refuses a construct as unsupported, as an issue's `reject`
/// resolution does where the issue's readings would give it different
/// results. The document isn't wrong: tcs-xtce hasn't been told how to
/// read it, and `--skip-unsupported` leaves out what uses it.
///
/// # Arguments
///
/// * `tag`    - The issue's tag, one of [`ISSUES`].
/// * `where_` - What has the construct, for the message.
/// * `what`   - The construct, and why the readings differ on it.
///
/// # Returns
///
/// Never.
///
/// # Errors
///
/// Always Unsupported, naming the issue and the resolutions that relax
/// it.
///
/// # Panics
///
/// If the issue is unknown.
pub fn rejected<T>(tag: &str, where_: &str, what: &str) -> Result<T, Error> {
    crate::model::unsupported(rejection(tag, where_, what))
}

/// Refuses a construct as unsupported, as [`rejected`] does, where no
/// resolution of the issue reads it: the issue's other resolutions read
/// other constructs, and so aren't offered.
///
/// # Arguments
///
/// * `tag`    - The issue's tag, one of [`ISSUES`].
/// * `where_` - What has the construct, for the message.
/// * `what`   - The construct, and why no reading is reasonable.
///
/// # Returns
///
/// Never.
///
/// # Errors
///
/// Always Unsupported, naming the issue.
///
/// # Panics
///
/// If the issue is unknown.
pub fn rejected_only<T>(
    tag: &str,
    where_: &str,
    what: &str,
) -> Result<T, Error> {
    crate::model::unsupported(rejection_only(tag, where_, what))
}

/// Refuses a construct as unsupported, as [`rejected`] does, or as the
/// issue's `tcsxtce-<major>` pin does where the version it names refused
/// the construct, though it read the issue otherwise elsewhere.
///
/// # Arguments
///
/// * `tag`    - The issue's tag, one of [`ISSUES`].
/// * `where_` - What has the construct, for the message.
/// * `what`   - The construct, and why the readings differ on it.
/// * `pinned` - Whether the issue's pin refuses it, rather than `reject`.
///
/// # Returns
///
/// Never.
///
/// # Errors
///
/// Always Unsupported, naming the issue and the resolutions that relax
/// it.
///
/// # Panics
///
/// If the issue is unknown.
pub fn rejected_as<T>(
    tag: &str,
    where_: &str,
    what: &str,
    pinned: bool,
) -> Result<T, Error> {
    crate::model::unsupported(rejection_as(tag, where_, what, pinned))
}

/// Gives the rounding a reading of `--resolve-open calibrated-rounding`
/// (undefined 14) gives every value it makes an integer: half away from
/// zero, half to even or towards zero; none under `half-up`, which rounds
/// half up through a calibrator and towards zero without one, as Yamcs
/// does, and under `reject`, which refuses where that and the others
/// differ.
///
/// # Arguments
///
/// * `reading` - The reading.
///
/// # Returns
///
/// The rounding, or `None` where it depends on whether a calibrator gives
/// the value.
pub fn round_all(reading: &str) -> Option<crate::packet::Rounding> {
    use crate::packet::Rounding;
    match reading {
        "half-away" => Some(Rounding::HalfAway),
        "half-even" => Some(Rounding::HalfEven),
        "toward-zero" => Some(Rounding::Trunc),
        _ => None,
    }
}

/// Gives how a value is rounded to an integer under a reading of
/// `--resolve-open calibrated-rounding` (undefined 14).
///
/// # Arguments
///
/// * `all`        - The rounding the reading gives every value, as
///                  [`round_all`] gives it.
/// * `calibrated` - Whether a calibrator, or its inverse, gives the value.
///
/// # Returns
///
/// The rounding: `all`, or else half up through a calibrator, negatives
/// made 0 for an unsigned integer, as Yamcs's `NumericCalibratorProc`
/// does, and towards zero without one, as its `ArgumentTypeProcessor`
/// does.
pub fn rounding(
    all: Option<crate::packet::Rounding>,
    calibrated: bool,
) -> crate::packet::Rounding {
    use crate::packet::Rounding;
    match all {
        Some(r) => r,
        None if calibrated => Rounding::HalfUp,
        None => Rounding::Trunc,
    }
}

/// How each issue XTCE leaves open is resolved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolutions {
    /// Each issue's resolution, in the order of [`ISSUES`].
    chosen: [&'static str; ISSUES.len()],
    /// Each issue's pinned tcs-xtce major version, where a
    /// `tcsxtce-<major>` chose its resolution, in the order of
    /// [`ISSUES`].
    pinned: [Option<u32>; ISSUES.len()],
    /// Whether `--resolve-open` named each issue, in the order of
    /// [`ISSUES`].
    given: [bool; ISSUES.len()],
    /// The implementations `--match-implementation` named for each
    /// departure, in the order of [`DEPARTURES`], as given.
    matched: [Vec<&'static str>; DEPARTURES.len()],
}

impl Default for Resolutions {
    /// The defaults: each issue's first resolution.
    fn default() -> Self {
        let mut chosen = [""; ISSUES.len()];
        for (c, i) in chosen.iter_mut().zip(ISSUES.iter()) {
            *c = i.resolutions[0];
        }
        Resolutions {
            chosen,
            pinned: [None; ISSUES.len()],
            given: [false; ISSUES.len()],
            matched: Default::default(),
        }
    }
}

impl Resolutions {
    /// Parses `--resolve-open` values: each a comma-separated list of
    /// `issue:resolution`, `issue:tcsxtce-<major>` or
    /// `all:tcsxtce-<major>`; a later one for the same issue wins.
    ///
    /// # Arguments
    ///
    /// * `texts` - The values, in the order given.
    ///
    /// # Returns
    ///
    /// The resolutions.
    ///
    /// # Errors
    ///
    /// Invalid, if an item isn't one of those forms, names an unknown
    /// issue or resolution, or a version that is
    /// newer than this tcs-xtce, has a minor number, or predates the
    /// issue.
    pub fn parse<'s, I>(texts: I) -> Result<Self, Error>
    where
        I: IntoIterator<Item = &'s str>,
    {
        let mut out = Resolutions::default();
        for text in texts {
            for item in text.split(',').map(str::trim) {
                if item.is_empty() {
                    continue;
                }
                let Some((issue, resolution)) = item.split_once(':') else {
                    return Err(invalid(format!(
                        "'{item}' is not issue:resolution"
                    )));
                };
                out.set(issue.trim(), resolution.trim())?;
            }
        }
        Ok(out)
    }

    /// Reads a `tcsxtce-<major>` pin.
    ///
    /// # Arguments
    ///
    /// * `item`    - The whole item, for messages.
    /// * `version` - What follows `tcsxtce-`.
    ///
    /// # Returns
    ///
    /// The major version.
    ///
    /// # Errors
    ///
    /// Invalid, if it isn't a number, has a minor number, or is newer
    /// than this tcs-xtce.
    fn version(item: &str, version: &str) -> Result<u32, Error> {
        let all_digits =
            |t: &str| !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit());
        let (major, minor) = match version.split_once('.') {
            Some((a, b)) => (a, Some(b)),
            None => (version, None),
        };
        let n = match (all_digits(major), minor) {
            (true, None) => major.parse::<u32>().ok(),
            (true, Some(m)) if all_digits(m) => {
                return Err(invalid(format!(
                    "'{item}' names a minor version, which isn't allowed, \
                     as resolutions change only with a major version: \
                     give {PIN}{major}"
                )));
            }
            _ => None,
        };
        let Some(n) = n else {
            return Err(invalid(format!(
                "'{item}' doesn't name a tcs-xtce version: give \
                 {PIN}<major>, such as {PIN}0"
            )));
        };
        let running = running_major();
        if n > running {
            return Err(invalid(format!(
                "'{item}' names tcs-xtce {n}, newer than this one, version \
                 {}: give {PIN}{running} or earlier",
                env!("CARGO_PKG_VERSION")
            )));
        }
        Ok(n)
    }

    /// Pins one issue to the resolution a tcs-xtce major version took
    /// by default.
    ///
    /// # Arguments
    ///
    /// * `i`     - The issue's index in [`ISSUES`].
    /// * `major` - The major version.
    /// * `item`  - The item that asked, for messages.
    ///
    /// # Errors
    ///
    /// Invalid, if the issue is newer than that version.
    fn pin(&mut self, i: usize, major: u32, item: &str) -> Result<(), Error> {
        let is = &ISSUES[i];
        if major < is.since {
            return Err(invalid(format!(
                "'{item}': tcs-xtce {major} had no issue {}; it was first \
                 in tcs-xtce {}, so give {PIN}{} or later",
                is.tag, is.since, is.since
            )));
        }
        let at = (major - is.since) as usize;
        self.chosen[i] =
            is.versions.get(at).copied().unwrap_or(is.resolutions[0]);
        self.pinned[i] = Some(major);
        Ok(())
    }

    /// Resolves one issue, or every issue with `all`.
    ///
    /// # Arguments
    ///
    /// * `issue`      - The issue's tag, or `all`.
    /// * `resolution` - The resolution, or `tcsxtce-<major>`.
    ///
    /// # Errors
    ///
    /// Invalid, if either is unknown, naming the ones that
    /// are; if `all` names anything but a version; or if the version is
    /// one [`Resolutions::parse`] refuses.
    pub fn set(&mut self, issue: &str, resolution: &str) -> Result<(), Error> {
        let item = format!("{issue}:{resolution}");
        if let Some(d) = DEPARTURES.iter().find(|d| d.tag == issue) {
            if !ISSUES.iter().any(|is| is.tag == issue) {
                return Err(invalid(format!(
                    "{issue} is a departure from XTCE ({}), not something \
                     XTCE leaves open: give it to --match-implementation",
                    d.statement
                )));
            }
        }
        let pinned = resolution.strip_prefix(PIN);
        if issue == "all" {
            let Some(v) = pinned else {
                return Err(invalid(format!(
                    "'{item}': all takes only a version, \
                     all:{PIN}<major>, which pins every issue that \
                     version had"
                )));
            };
            let major = Self::version(&item, v)?;
            for (i, is) in ISSUES.iter().enumerate() {
                if is.since <= major {
                    self.pin(i, major, &item)?;
                }
            }
            return Ok(());
        }
        let Some(i) = ISSUES.iter().position(|is| is.tag == issue) else {
            let all: Vec<&str> = ISSUES.iter().map(|is| is.tag).collect();
            return Err(invalid(format!(
                "no issue '{issue}'; the issues are {}, and all",
                all.join(", ")
            )));
        };
        self.given[i] = true;
        if let Some(v) = pinned {
            let major = Self::version(&item, v)?;
            return self.pin(i, major, &item);
        }
        let is = &ISSUES[i];
        let Some(r) = is.resolutions.iter().find(|r| **r == resolution) else {
            return Err(invalid(format!(
                "{issue} has no resolution '{resolution}'; its resolutions \
                 are {}, and {PIN}<major>",
                is.resolutions.join(", ")
            )));
        };
        self.chosen[i] = r;
        self.pinned[i] = None;
        Ok(())
    }

    /// Adds `--match-implementation` values: each a comma-separated list
    /// of `departure:implementation`.
    ///
    /// # Arguments
    ///
    /// * `texts` - The values, in the order given.
    ///
    /// # Errors
    ///
    /// Invalid, if an item isn't `departure:implementation`, names an
    /// unknown departure or implementation, gives one departure two
    /// implementations that depart differently, or names a departure
    /// `--resolve-open` also names.
    pub fn match_implementations<'s, I>(
        &mut self,
        texts: I,
    ) -> Result<(), Error>
    where
        I: IntoIterator<Item = &'s str>,
    {
        for text in texts {
            for item in text.split(',').map(str::trim) {
                if item.is_empty() {
                    continue;
                }
                let Some((tag, imp)) = item.split_once(':') else {
                    return Err(invalid_match(format!(
                        "'{item}' is not departure:implementation"
                    )));
                };
                self.match_one(tag.trim(), imp.trim())?;
            }
        }
        Ok(())
    }

    /// Adds one `--match-implementation` item.
    ///
    /// # Arguments
    ///
    /// * `tag` - The departure's tag.
    /// * `imp` - The implementation.
    ///
    /// # Errors
    ///
    /// As [`Resolutions::match_implementations`]'s.
    fn match_one(&mut self, tag: &str, imp: &str) -> Result<(), Error> {
        let Some(i) = DEPARTURES.iter().position(|d| d.tag == tag) else {
            let all: Vec<&str> = DEPARTURES.iter().map(|d| d.tag).collect();
            let hint = if ISSUES.iter().any(|is| is.tag == tag) {
                ": it is something XTCE leaves open, which \
                 --resolve-open resolves"
            } else {
                ""
            };
            return Err(invalid_match(format!(
                "no departure '{tag}'{hint}; the departures are {}",
                all.join(", ")
            )));
        };
        let d = &DEPARTURES[i];
        let Some((name, does)) =
            d.implementations.iter().find(|(n, _)| *n == imp)
        else {
            let all: Vec<&str> =
                d.implementations.iter().map(|(n, _)| *n).collect();
            return Err(invalid_match(format!(
                "{tag} has no implementation '{imp}'; its implementations \
                 are {}",
                all.join(", ")
            )));
        };
        if let Some(j) = ISSUES.iter().position(|is| is.tag == tag) {
            // A resolution that does what the implementation does agrees
            // with it.
            let agrees =
                AGREEING.iter().any(|a| *a == (tag, self.chosen[j], *name));
            if self.given[j] && !agrees {
                return Err(invalid_match(format!(
                    "{tag} is given to --resolve-open too: give it to one \
                     of them"
                )));
            }
        }
        if let Some(other) = self.matched[i].iter().find(|o| {
            d.implementations.iter().any(|(n, x)| n == *o && x != does)
        }) {
            return Err(invalid_match(format!(
                "{tag}:{other} and {tag}:{imp} depart differently: give \
                 one of them"
            )));
        }
        if !self.matched[i].contains(name) {
            self.matched[i].push(name);
        }
        Ok(())
    }

    /// Says whether `--match-implementation` copies a departure.
    ///
    /// # Arguments
    ///
    /// * `tag` - The departure's tag, one of [`DEPARTURES`].
    ///
    /// # Returns
    ///
    /// What it does, as [`DEPARTURES`] names it, if it is copied.
    ///
    /// # Panics
    ///
    /// If the departure is unknown.
    pub fn departs(&self, tag: &str) -> Option<&'static str> {
        let i = DEPARTURES
            .iter()
            .position(|d| d.tag == tag)
            .unwrap_or_else(|| panic!("no departure {tag}"));
        let first = self.matched[i].first()?;
        DEPARTURES[i]
            .implementations
            .iter()
            .find(|(n, _)| n == first)
            .map(|(_, does)| *does)
    }

    /// Lists, for a generated file's header, the departures
    /// `--match-implementation` copies.
    ///
    /// # Returns
    ///
    /// `departure:implementation` for each, in the order of
    /// [`DEPARTURES`].
    pub fn matched(&self) -> Vec<String> {
        DEPARTURES
            .iter()
            .zip(self.matched.iter())
            .flat_map(|(d, m)| m.iter().map(move |n| format!("{}:{n}", d.tag)))
            .collect()
    }

    /// Finds an issue.
    ///
    /// # Arguments
    ///
    /// * `issue` - The issue's tag, one of [`ISSUES`].
    ///
    /// # Returns
    ///
    /// Its index in [`ISSUES`].
    ///
    /// # Panics
    ///
    /// If the issue is unknown.
    fn index(issue: &str) -> usize {
        ISSUES
            .iter()
            .position(|is| is.tag == issue)
            .unwrap_or_else(|| panic!("no issue {issue}"))
    }

    /// Gives an issue's resolution.
    ///
    /// # Arguments
    ///
    /// * `issue` - The issue's tag, one of [`ISSUES`].
    ///
    /// # Returns
    ///
    /// Its resolution.
    ///
    /// # Panics
    ///
    /// If the issue is unknown.
    pub fn get(&self, issue: &str) -> &'static str {
        self.chosen[Self::index(issue)]
    }

    /// Says whether an issue has a resolution.
    ///
    /// # Arguments
    ///
    /// * `issue`      - The issue's tag, one of [`ISSUES`].
    /// * `resolution` - One of its resolutions.
    ///
    /// # Returns
    ///
    /// Whether the issue has that resolution.
    ///
    /// # Panics
    ///
    /// If the issue is unknown, or has no such resolution, which would
    /// make the question always false.
    pub fn is(&self, issue: &str, resolution: &str) -> bool {
        let i = Self::index(issue);
        assert!(
            ISSUES[i].resolutions.contains(&resolution),
            "{issue} has no resolution {resolution}"
        );
        self.chosen[i] == resolution
    }

    /// Says whether a `tcsxtce-<major>` pin chose an issue's resolution,
    /// and which version it named, for an issue whose pinned reading
    /// differs from the resolution it gives in some case.
    ///
    /// # Arguments
    ///
    /// * `issue` - The issue's tag, one of [`ISSUES`].
    ///
    /// # Returns
    ///
    /// The major version, if a pin chose it.
    ///
    /// # Panics
    ///
    /// If the issue is unknown.
    pub fn pinned(&self, issue: &str) -> Option<u32> {
        self.pinned[Self::index(issue)]
    }

    /// Lists the resolutions that aren't the defaults.
    ///
    /// # Returns
    ///
    /// `issue:resolution` for each, in the order of [`ISSUES`].
    pub fn changed(&self) -> Vec<String> {
        ISSUES
            .iter()
            .zip(self.chosen.iter())
            .filter(|(is, c)| is.resolutions[0] != **c)
            .map(|(is, c)| format!("{}:{c}", is.tag))
            .collect()
    }

    /// Lists, for a generated file's header, the resolutions that aren't
    /// the defaults and those a version chose, each as it was named and,
    /// for a version, what it resolved to.
    ///
    /// # Returns
    ///
    /// `issue:resolution` or `issue:tcsxtce-<major> (resolution)` for
    /// each, in the order of [`ISSUES`].
    pub fn named(&self) -> Vec<String> {
        ISSUES
            .iter()
            .zip(self.chosen.iter().zip(self.pinned.iter()))
            .filter(|(is, (c, p))| p.is_some() || is.resolutions[0] != **c)
            .map(|(is, (c, p))| match p {
                Some(v) => format!("{}:{PIN}{v} ({c})", is.tag),
                None => format!("{}:{c}", is.tag),
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Parses a value expected to be refused, and gives the message.
    ///
    /// # Arguments
    ///
    /// * `bad` - The `--resolve-open` value.
    ///
    /// # Returns
    ///
    /// The error's text.
    fn refused(bad: &str) -> String {
        match Resolutions::parse([bad]) {
            Err(Error::Invalid(m)) => m.to_string(),
            other => panic!("{bad}: {other:?}"),
        }
    }

    #[test]
    fn parses_and_refuses() {
        let r = Resolutions::parse([
            "overlap:runtime-error, base-type-merge:replace-or-merge",
            "base-type-merge:reject",
        ])
        .unwrap();
        assert_eq!(r.changed(), ["overlap:runtime-error"]);
        assert_eq!(r.get("calibrated-rounding"), "reject");
        assert!(r.is("overlap", "runtime-error"));
        for bad in ["overlap=reject", "nope:x", "overlap:maybe"] {
            refused(bad);
        }
    }

    #[test]
    fn every_issue_rejects_and_its_versions_fit() {
        for is in ISSUES {
            if NO_REJECT.contains(&is.tag) {
                assert!(!is.resolutions.contains(&"reject"), "{}", is.tag);
                assert_eq!(is.resolutions[0], "runtime-error", "{}", is.tag);
                continue;
            }
            assert!(is.resolutions.contains(&"reject"), "{}", is.tag);
            assert_eq!(is.resolutions[0], "reject", "{}", is.tag);
            assert!(!is.versions.is_empty(), "{}", is.tag);
            assert!(is.since <= running_major());
            for v in is.versions {
                assert!(is.resolutions.contains(v), "{}", is.tag);
            }
        }
    }

    /// Reads the manual's table of `--resolve-open` issues: each issue's
    /// tag, with its resolutions in the order the table gives them.
    ///
    /// # Returns
    ///
    /// The issues, in the table's order.
    ///
    /// # Panics
    ///
    /// If the manual can't be read or has no such table.
    fn manual_table() -> Vec<(String, Vec<String>)> {
        let path =
            concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/tcs-xtce.rst");
        let text = std::fs::read_to_string(path).expect("the manual");
        let start = text
            .find(".. list-table:: The open issues and their resolutions")
            .expect("the table");
        let end = text[start..]
            .find("\nMatching other implementations")
            .expect("the table's end");
        let mut out: Vec<(String, Vec<String>)> = Vec::new();
        let mut row_start = false;
        for line in text[start..start + end].lines() {
            if let Some(rest) = line.strip_prefix("   * -") {
                row_start = true;
                let tag = rest.trim().trim_matches('`');
                if !tag.is_empty() && tag != "Issue" {
                    out.push((tag.to_string(), Vec::new()));
                }
            } else if row_start {
                row_start = false;
                if let (Some(rest), Some(last)) =
                    (line.strip_prefix("     - "), out.last_mut())
                {
                    for r in rest.split(", ") {
                        last.1.push(r.trim_matches('`').to_string());
                    }
                }
            }
        }
        out
    }

    #[test]
    fn issues_are_alphabetical_as_the_manuals_table_lists_them() {
        let tags: Vec<&str> = ISSUES.iter().map(|i| i.tag).collect();
        let mut sorted = tags.clone();
        sorted.sort_unstable();
        assert_eq!(tags, sorted, "ISSUES isn't alphabetical by tag");
        let table = manual_table();
        let named: Vec<&str> = table.iter().map(|(t, _)| t.as_str()).collect();
        assert_eq!(named, tags, "the manual's table differs from ISSUES");
        for (is, (_, res)) in ISSUES.iter().zip(&table) {
            assert_eq!(is.resolutions, res.as_slice(), "{}", is.tag);
        }
    }

    #[test]
    fn versions_pin_resolutions() {
        let r = Resolutions::parse(["all:tcsxtce-0,overlap:runtime-error"])
            .unwrap();
        assert_eq!(r.get("valid-range"), "runtime-error");
        assert_eq!(r.get("overlap"), "runtime-error");
        let named = r.named();
        let pinned = "valid-range:tcsxtce-0 (runtime-error)".to_string();
        assert!(named.contains(&pinned));
        assert!(named.contains(&"overlap:runtime-error".into()));
        assert!(r.changed().contains(&"overlap:runtime-error".into()));
        let r = Resolutions::parse([
            "calibrated-rounding:half-away,calibrated-rounding:tcsxtce-0",
        ])
        .unwrap();
        assert_eq!(r.get("calibrated-rounding"), "half-up");
        assert_eq!(r.named(), ["calibrated-rounding:tcsxtce-0 (half-up)"]);
        let m = refused("calibrated-rounding:tcsxtce-0.9");
        assert!(m.contains("minor version"), "{m}");
        let m = refused(&format!(
            "calibrated-rounding:tcsxtce-{}",
            running_major() + 1
        ));
        assert!(m.contains("newer than this one"), "{m}");
        for bad in [
            "calibrated-rounding:tcsxtce-",
            "calibrated-rounding:tcsxtce-x",
            "all:reject",
        ] {
            refused(bad);
        }
    }

    /// The issues whose default was another reading before `reject`
    /// became every issue's default, each with that reading.
    const OLD_DEFAULTS: [(&str, &str); 87] = [
        ("absent-compare", "absent-lowest"),
        ("alarm-bounds", "bound-in-alarm"),
        ("alarm-context-count", "one-count"),
        ("alarm-disabled", "chosen"),
        ("alarm-kinds", "most-severe"),
        ("alarm-level-change", "immediate"),
        ("alarm-match", "whole"),
        ("alarm-nesting", "most-severe"),
        ("algorithm-names", "share"),
        ("algorithm-output", "double"),
        ("algorithm-output-value", "engineering"),
        ("argument-calibrated", "as-parameter"),
        ("argument-no-value", "zero"),
        ("array-order", "row-major"),
        ("base-assignments", "optional"),
        ("base-type-merge", "table-rules"),
        ("bcd-size", "nibbles"),
        ("binary-partial", "right-aligned"),
        ("binary-span", "exact-bits"),
        ("bit-order-scope", "per-byte"),
        ("block-step-values", "any-source"),
        ("boolean-strings", "capitalized"),
        ("boolean-value", "boolean"),
        ("boolean-values", "either"),
        ("calendar-units", "mean"),
        ("calibrated-rounding", "half-up"),
        ("calibration-precision", "libm"),
        ("calibrator-this", "raw"),
        ("change-rate-span", "samples"),
        ("change-sign", "signed"),
        ("charset-byte-order", "charset-wins"),
        ("check-size", "low-bits"),
        ("check-span", "to-field"),
        ("command-calibrator", "invert"),
        ("command-container-base", "no-extend"),
        ("command-criteria", "checked"),
        ("complement", "bitwise"),
        ("context-alarms", "first-active"),
        ("context-no-match", "raw"),
        ("crc-direction", "cancel"),
        ("derived-match", "first"),
        ("double-overflow", "infinity"),
        ("enum-number", "label-first"),
        ("fixed-value-check", "ignore"),
        ("fixed-value-short", "zero-extend"),
        ("float-compare", "double"),
        ("float-overflow", "ieee-overflow"),
        ("included-assignment", "checked"),
        ("instance-past", "in-packet"),
        ("instance-zero", "last"),
        ("integer-prefix", "prefixed"),
        ("json-initial", "strict"),
        ("message-container", "with-base"),
        ("meta-command-ref", "alias"),
        ("min-conformance", "one"),
        ("mixed-bit-order", "share-octet"),
        ("modulo-sign", "floored"),
        ("multi-range-outside", "watch"),
        ("name-characters", "permissive"),
        ("name-scope", "upward"),
        ("non-abstract-base", "derived"),
        ("overlap", "overwrite"),
        ("path-scope", "exact"),
        ("progress-stage", "as-given"),
        ("range-form", "outside"),
        ("repeat-count", "count-all"),
        ("segment-order", "msb-first"),
        ("segment-repeat-order", "count-up"),
        ("sending-inheritance", "inherit"),
        ("significance-inheritance", "override"),
        ("size-tag-byte-order", "most-significant-first"),
        ("size-tag-unit", "bytes"),
        ("spline-extrapolate", "end-segment"),
        ("spline-order", "per-segment"),
        ("starting-index", "offset"),
        ("string-bit-order", "per-byte"),
        ("string-fixed-padding", "keep-padding"),
        ("string-size-includes", "counted-in"),
        ("string-sizes", "tag-or-terminator"),
        ("sync-check", "consecutive"),
        ("transform-check", "before"),
        ("unlisted-enum", "runtime-error"),
        ("unused-bits", "unchecked"),
        ("utf-byte-order", "follow-byte-order"),
        ("valid-range", "runtime-error"),
        ("valid-range-domain", "calibrated"),
        ("valid-range-inheritance", "override"),
    ];

    #[test]
    fn version_0_pins_give_the_old_defaults() {
        let all = Resolutions::parse(["all:tcsxtce-0"]).unwrap();
        let none = Resolutions::default();
        for is in ISSUES {
            let first = is.resolutions[0];
            assert_eq!(none.get(is.tag), first, "{}", is.tag);
            let old = OLD_DEFAULTS
                .iter()
                .find(|(t, _)| *t == is.tag)
                .map_or(first, |(_, o)| *o);
            assert_eq!(all.get(is.tag), old, "{}", is.tag);
            let one =
                Resolutions::parse([format!("{}:tcsxtce-0", is.tag).as_str()])
                    .unwrap();
            assert_eq!(one.get(is.tag), old, "{}", is.tag);
        }
    }

    #[test]
    fn version_1_pins_give_the_defaults() {
        // 1.0 made reject the default of every issue that has one, so
        // tcsxtce-1 gives it, not major version 0's other default; an issue
        // without reject keeps its first resolution.
        for (i, is) in ISSUES.iter().enumerate() {
            let mut r = Resolutions::default();
            r.pin(i, 1, "all:tcsxtce-1").unwrap();
            assert_eq!(r.get(is.tag), is.resolutions[0], "{}", is.tag);
        }
    }

    #[test]
    fn rejections_name_what_relaxes_them() {
        let m = rejection("overlap", "P", "it overlaps");
        assert!(m.contains("--resolve-open overlap:reject rejects it"));
        assert!(m.contains("overwrite, runtime-error"), "{m}");
        assert!(m.ends_with("overlap:tcsxtce-0 or all:tcsxtce-0"), "{m}");
        assert!(m.contains("tcs-xtce 0 took by default, overwrite"), "{m}");
        let m = rejection("negative-size", "P", "it is -1");
        assert!(m.contains("its other resolution, rest-of-packet"), "{m}");
        assert!(!m.contains("tcsxtce-0"), "{m}");
        let m = rejection_as("absent-compare", "P", "it may be absent", true);
        assert!(m.contains("absent-compare:tcsxtce-0 rejects it"), "{m}");
        assert!(m.contains("as tcs-xtce 0 did"), "{m}");
        assert!(!m.contains("all:tcsxtce-0"), "{m}");
        let m = rejection("transform-size", "P", "it isn't bytes");
        assert!(m.contains("tcs-xtce has no reading of it"), "{m}");
        assert!(m.ends_with("change the document"), "{m}");
        assert!(matches!(
            rejected::<()>("overlap", "P", "it overlaps"),
            Err(Error::Unsupported(_))
        ));
    }

    /// Adds a `--match-implementation` value expected to be refused, and
    /// gives the message.
    ///
    /// # Arguments
    ///
    /// * `resolve` - The `--resolve-open` value given with it.
    /// * `bad`     - The `--match-implementation` value.
    ///
    /// # Returns
    ///
    /// The error's text.
    fn unmatched(resolve: &str, bad: &str) -> String {
        let mut r = Resolutions::parse([resolve]).unwrap();
        match r.match_implementations([bad]) {
            Err(Error::Invalid(m)) => m.to_string(),
            other => panic!("{bad}: {other:?}"),
        }
    }

    #[test]
    fn departures_are_matched() {
        let mut r = Resolutions::default();
        assert_eq!(r.departs("bit-order"), None);
        r.match_implementations(["bit-order:yamcs,bit-order:spp"])
            .unwrap();
        r.match_implementations(["container-size:yamcs"]).unwrap();
        assert_eq!(r.departs("bit-order"), Some("ignore"));
        assert_eq!(r.departs("container-size"), Some("unpadded"));
        assert_eq!(r.departs("aggregate-array"), None);
        assert_eq!(
            r.matched(),
            ["bit-order:yamcs", "bit-order:spp", "container-size:yamcs"]
        );
        // A departure doesn't change the resolutions.
        assert!(r.changed().is_empty());
    }

    #[test]
    fn match_errors_say_what_is_wrong() {
        for (resolve, bad, says) in [
            ("", "bit-order", "is not departure:implementation"),
            (
                "",
                "calibrated-rounding:half-up",
                "something XTCE leaves open",
            ),
            ("", "nothing:yamcs", "no departure 'nothing'"),
            ("", "container-size:spp", "its implementations are yamcs"),
            // A relative path searched upward is a reading of undefined
            // 91 now, --resolve-open path-scope:upward, not a departure.
            ("", "name-path:yamcs", "no departure 'name-path'"),
            (
                "",
                "utf-byte-order:yamcs,utf-byte-order:spp",
                "depart differently",
            ),
            (
                "partial-byte-order:padded-bytes-reversed",
                "partial-byte-order:yamcs",
                "given to --resolve-open too",
            ),
        ] {
            let m = unmatched(resolve, bad);
            assert!(m.contains(says), "{bad}: {m}");
            assert!(m.starts_with("--match-implementation: "), "{m}");
        }
    }

    #[test]
    fn departures_given_to_resolve_open_point_to_match_implementation() {
        let m = refused("bit-order:yamcs");
        assert!(m.contains("give it to --match-implementation"), "{m}");
    }
}
