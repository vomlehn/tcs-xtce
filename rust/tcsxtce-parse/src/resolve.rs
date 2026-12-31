//! The resolutions of what XTCE leaves open, which `--resolve-open`
//! chooses: for each issue, a tag, and the ways tcs-xtce can take it, the
//! first the default. See "Where XTCE is undefined, incomplete,
//! ambiguous or contradictory" in docs/tcs-xtce.rst.
//!
//! Every issue but those in [`NO_REJECT`] has the resolution `reject`,
//! its default but for those in [`REJECT_NOT_DEFAULT`], which rejects a
//! document only where the issue's readings would give it different
//! results, as unsupported rather than invalid.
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
pub const NO_REJECT: [&str; 6] = [
    "constant-changed",
    "excluded-value",
    "missing-terminator",
    "spline-outside",
    "trailing-data",
    "undefined-arithmetic",
];

/// The issues that have the resolution `reject` but whose default is
/// another, as the user approved for each: `path-scope` (undefined 91,
/// 2026-12-22) looks for a relative path from each enclosing SpaceSystem
/// in turn, as Yamcs does, although the Element Description reads as
/// `exact`, an exception the user made to following it and to never
/// making another implementation's behaviour the default, with a note
/// asking the XTCE committee to settle the point; `signed-encoding`
/// (contradictory 54, 2026-12-20) keeps the schema's reading, which
/// tcs-xtce has always taken, as its refusal would refuse every integer
/// type whose encoding is unsigned and whose `signed` is left at its
/// default.
pub const REJECT_NOT_DEFAULT: [&str; 2] = ["path-scope", "signed-encoding"];

/// The resolutions the user chose for an issue that tcs-xtce lists but
/// doesn't implement yet, each with the tag, the resolution and why:
/// what they read is the work of a processor, which keeps values from
/// one packet to the next and runs on a clock, not of a codec, which
/// takes each packet alone, or, for `change-seconds-span:per-second`,
/// needs storage that nothing bounds. `--resolve-open` refuses them.
pub const NOT_IMPLEMENTED: &[(&str, &str, &str)] = &[
    (
        "alarm-reevaluation",
        "any-named",
        "an alarm evaluated again on an update of another parameter it \
         names, in a packet without the alarm's own, needs that \
         parameter's latest value from an earlier packet",
    ),
    (
        "change-seconds-span",
        "per-second",
        "a change over spanOfInterestInSeconds needs every sample of the \
         last spanOfInterestInSeconds kept, a number nothing in the \
         document bounds, so the alarm monitor would allocate as it runs",
    ),
    (
        "derivation-order",
        "*",
        "the run-time codec runs no algorithms, so neither order of the \
         algorithms and the alarms and ValidityConditions that read their \
         outputs can be followed: both wait for a processor of the data",
    ),
    (
        "no-value-yet-alarm",
        "*",
        "tcs-xtce doesn't yet evaluate an alarm on a value withheld under \
         --resolve-open validity-effect",
    ),
    (
        "no-value-yet-constraint",
        "*",
        "tcs-xtce doesn't evaluate a TransmissionConstraint: it gives it \
         to the application as data",
    ),
    (
        "no-value-yet-criterion",
        "*",
        "tcs-xtce doesn't yet give a custom criterion a value withheld \
         under --resolve-open validity-effect",
    ),
    (
        "no-value-yet-input",
        "*",
        "tcs-xtce runs an algorithm only on the inputs the packet that \
         triggers it holds, and never on a periodic trigger",
    ),
    (
        "no-value-yet-significance",
        "*",
        "tcs-xtce doesn't evaluate a ContextSignificance: it gives it to \
         the application as data",
    ),
    (
        "no-value-yet-time",
        "*",
        "tcs-xtce doesn't time-tag values: it ignores a TimeAssociation",
    ),
    (
        "trigger-update",
        "changed-value",
        "running an algorithm only when a value differs from the last needs \
         that value from an earlier packet",
    ),
    (
        "validity-without-packet",
        "on-set",
        "judging the ValidityCondition of a value no packet gives, as it \
         is set, is the work of the processor that sets it: the run-time \
         codec judges only what a packet gives",
    ),
    (
        "validity-without-packet",
        "on-set-and-initial",
        "judging the ValidityCondition of a value no packet gives, as it \
         is set and for its initialValue at processor start, is the work \
         of a processor: the run-time codec judges only what a packet \
         gives",
    ),
];

/// Finds why tcs-xtce refuses one of an issue's resolutions as not
/// implemented.
///
/// # Arguments
///
/// * `tag`        - The issue's tag.
/// * `resolution` - The resolution.
///
/// # Returns
///
/// Why, from [`NOT_IMPLEMENTED`], where an entry names the resolution,
/// or every resolution but `reject` with `*`; `None` if it is
/// implemented.
pub fn not_implemented(tag: &str, resolution: &str) -> Option<&'static str> {
    NOT_IMPLEMENTED
        .iter()
        .find(|(t, r, _)| {
            *t == tag
                && (*r == resolution || (*r == "*" && resolution != "reject"))
        })
        .map(|(_, _, why)| *why)
}

/// The resolutions of [`ISSUES`] that tcs-xtce, unlike a processor of
/// the data, is to implement and doesn't yet, each with the tag, the
/// resolution (`*` for every one but `reject`) and why: giving one is an
/// error that says so, naming what it waits for.
const NOT_BUILT: &[(&str, &str, &str)] = &[
    (
        "character-width-12",
        "limit",
        "it needs the run-time codec and the generated code to refuse a \
         value holding a character beyond a string type's characterWidth, \
         which XTCE 1.3, into which tcs-xtce converts an XTCE 1.2 \
         document, has no way to say (undefined 180)",
    ),
    (
        "context-run",
        "*",
        "it reads a run of alarm samples counted for each context apart, \
         which only alarm-context-count:count-per-context, not implemented \
         yet, counts (undefined 89)",
    ),
    (
        "raw-of-unencoded",
        "encode",
        "it needs the run-time codec to work out, as the current value \
         table is read, the raw value of a value no packet gave, through \
         the inverse of its type's calibrator and its encoding, refusing \
         one that doesn't come back exactly, and that path isn't built \
         (incomplete 35)",
    ),
    (
        "restricted-stage-empty",
        "*",
        "it needs a field in the report of a meta-command's Interlock, \
         alarm suspensions and parameters to set, carried through the C, \
         C++ and Python bridges, saying how a wait for a stage ends, or \
         whether the parameter is set, when every verifier of the stage \
         leaves out the values sent, and that field isn't designed yet \
         (undefined 157)",
    ),
    (
        "withheld-across-packets",
        "last-valid",
        "it needs a second value kept beside each such parameter's latest, \
         and two questions of its own settled first: whether a value \
         recorded unjudged, as a setter's is, counts as valid, and what an \
         earlier instance reads (undefined 119)",
    ),
];

/// Finds why tcs-xtce refuses one of an issue's resolutions as not built
/// yet.
///
/// # Arguments
///
/// * `tag`        - The issue's tag.
/// * `resolution` - The resolution.
///
/// # Returns
///
/// Why, from [`NOT_BUILT`], where an entry names the resolution, or every
/// resolution but `reject` with `*`; `None` if it is built.
fn not_built(tag: &str, resolution: &str) -> Option<&'static str> {
    NOT_BUILT
        .iter()
        .find(|(t, r, _)| {
            *t == tag
                && (*r == resolution || (*r == "*" && resolution != "reject"))
        })
        .map(|(_, _, why)| *why)
}

/// Lists the resolutions of an issue that tcs-xtce implements, other
/// than `reject`: those a refusal offers.
///
/// # Arguments
///
/// * `tag` - The issue's tag, one of [`ISSUES`].
///
/// # Returns
///
/// The resolutions, in [`ISSUES`]' order.
///
/// # Panics
///
/// If the issue is unknown.
pub fn implemented_others(tag: &str) -> Vec<&'static str> {
    ISSUES[Resolutions::index(tag)]
        .resolutions
        .iter()
        .copied()
        .filter(|r| {
            *r != "reject"
                && not_implemented(tag, r).is_none()
                && not_built(tag, r).is_none()
        })
        .collect()
}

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
/// default is now `reject`, or `runtime-error` for one of [`NO_REJECT`],
/// but was another resolution before.
///
/// # Arguments
///
/// * `tag`         - The issue's tag.
/// * `resolutions` - Its resolutions, the default first.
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
/// `--resolve-open` lists them. A slice, not an array, so that adding an
/// issue needs no count: two branches that each add one used to merge
/// their counts cleanly and wrongly.
pub const ISSUES: &[Issue] = &[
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
    // A parameter with an initialValue in an entry a packet may leave out,
    // such as one whose IncludeCondition doesn't hold (undefined 37):
    // refused, or given no value by a packet that leaves it out, as
    // tcs-xtce 0 read it, its initialValue only the value it starts with.
    // The readings initial-value and last-value are planned.
    was("absent-initial", &["reject", "absent"], &["absent"]),
    // Where an absolute path starts (undefined 101): refused where it
    // names something, as the readings never name the same thing; its
    // first name a root's, as tcs-xtce 0 read it; or that of a
    // SpaceSystem within the root of the reference's own tree.
    was(
        "absolute-path",
        &["reject", "root-named", "root-implied"],
        &["root-named"],
    ),
    // An abstract container or meta-command packed or unpacked as a packet
    // of its own (contradictory 61): refused at run time, as tcs-xtce 0
    // did, as the schema says one is never instantiated; or a packet of
    // its own entries, as the Green Book's inheritance example makes one.
    issue("abstract-packet", &["reject", "pack"]),
    // A check of an abstract container that abstract-packet:pack makes a
    // packet of its own, whose field only the containers derived from it
    // place (undefined 178): refused; a packet that is the container alone
    // failing to decode or encode, naming the check and its field; or such
    // a packet read and written without the check, with a warning, as
    // check-location:ignore reads a check that names no field.
    issue(
        "abstract-packet-check",
        &["reject", "runtime-error", "ignore"],
    ),
    // An aggregate's member of an array type, which the schema allows
    // and MemberType's documentation says is "not supported"
    // (contradictory 77): refused, as tcs-xtce 0 did, or laid out packed,
    // as any member, which --match-implementation aggregate-array:yamcs
    // gives too.
    issue("aggregate-array", &["reject", "allow"]),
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
    // When an alarm whose AlarmConditions or ContextMatch names another
    // parameter is evaluated again (incomplete 17): refused where the
    // other parameter comes in a packet without the alarm's own, as only
    // there may the readings differ; on an update of its own parameter,
    // with the other's latest value; also on each update of a parameter
    // it names, which needs a processor and isn't implemented; or only
    // with values from the same packet, as tcs-xtce 0 evaluated it.
    was(
        "alarm-reevaluation",
        &["reject", "own-update", "any-named", "same-packet"],
        &["same-packet"],
    ),
    // Algorithms whose outputs trigger, directly or through others, their
    // own algorithm (undefined 130): refused where a packet triggers one,
    // naming every link of the loop; or each algorithm run at most once
    // for each update from outside, as tcs-xtce 0, in which an output
    // triggers nothing, took it.
    was(
        "algorithm-loop",
        &["reject", "once-per-update"],
        &["once-per-update"],
    ),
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
    // useCalibratedValue on an argument's comparison (contradictory 38):
    // refused where its raw and calibrated values differ; read as for a
    // parameter, as the schema says and tcs-xtce 0 read it; or reversed
    // for command arguments, as the Element Description says.
    was(
        "argument-calibrated",
        &["reject", "as-telemetry", "reversed-for-commands"],
        &["as-telemetry"],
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
    // A base meta-command's argument whose initialValue, its own or its
    // type's, differs from the value a derived meta-command's
    // ArgumentAssignment gives it (undefined 37): refused, or the
    // assignment fixing the value, the initialValue only a starting value.
    // tcs-xtce 0's generated code read it as assignment-wins, but its
    // run-time codec refused to pack such a command until the program set
    // the assigned value, which the pin tcsxtce-0 still does.
    was(
        "assignment-initial",
        &["reject", "assignment-wins"],
        &["assignment-wins"],
    ),
    // Parts of one argument assigned in more than one meta-command of an
    // inheritance chain, or the argument whole in one and by parts in
    // another (undefined 174; the user, 2026-12-26): refused, as tcs-xtce 0
    // refused it as not yet supported; each part from the nearest
    // meta-command that assigns it; or a derived meta-command's
    // assignments to the argument replacing every one of its bases'.
    issue(
        "assignment-parts-inherited",
        &["reject", "merge-parts", "derived-replaces-argument"],
    ),
    // An ArgumentAssignmentList of a BaseMetaCommand that assigns one
    // argument, or one element or member of one, more than once (undefined
    // 172; the user, 2026-12-26): refused, or the last assignment taking
    // effect, as tcs-xtce 0 read it.
    was(
        "assignment-repeated",
        &["reject", "last-wins"],
        &["last-wins"],
    ),
    // An ArgumentAssignment to an element of an array argument whose size
    // is known only when the command is sent (undefined 175; the user,
    // 2026-12-26): refused, as tcs-xtce 0 refused it as not yet supported,
    // or accepted, with an array too short to hold the element a run-time
    // error when the command is sent.
    issue(
        "assignment-variable-element",
        &["reject", "refuse-if-short"],
    ),
    // An ArgumentAssignmentList that assigns an argument whole and an
    // element or member of it (undefined 173; the user, 2026-12-26):
    // refused, as tcs-xtce 0 refused it as not yet supported, or the whole
    // value with each part assigned replacing its piece of it.
    // `--match-implementation assignment-whole-and-part:yamcs` takes the
    // whole value and leaves the parts out, as Yamcs does.
    issue("assignment-whole-and-part", &["reject", "part-overrides"]),
    // An ArgumentAssignment whose argumentValue gives the whole value of an
    // array or an aggregate argument, a form XTCE gives only for an
    // initialValue (undefined 179; the user, 2026-12-26): refused, as
    // tcs-xtce 0 refused it as invalid, or read as JSON, as an
    // initialValue is, with every element and member given.
    issue("assignment-whole-value", &["reject", "json"]),
    // What an AutoInvert's badFramesToAutoInvert counts (ambiguous 114):
    // refused wherever a stream has an AutoInvert, frames' worth of bits
    // searched without finding the sync pattern, as tcs-xtce 0 counted, or
    // failed attempts to verify a pattern found.
    was(
        "auto-invert-count",
        &["reject", "bits-searched", "failed-verify"],
        &["bits-searched"],
    ),
    // Whether losing the lock on a stream AutoInvert has inverted undoes
    // the inversion (ambiguous 114): refused wherever a stream has an
    // AutoInvert, kept, as tcs-xtce 0 kept it, or undone.
    was(
        "auto-invert-lock-loss",
        &["reject", "keep", "revert"],
        &["keep"],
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
    // A bitwise operator, which the XTCE schema says to use only on
    // unsigned operands, with an operand that may be negative (undefined
    // 47): refused, or the operands taken as 64-bit two's complement
    // integers, as tcs-xtce 0 took them.
    was(
        "bitwise-signed",
        &["reject", "twos-complement"],
        &["twos-complement"],
    ),
    // A BlockMetaCommand with the name of a meta-command in its SpaceSystem
    // (ambiguous 19): refused, or the names kept apart, a reference then
    // meaning the meta-command.
    issue("block-names", &["reject", "separate"]),
    // A BlockMetaCommand's step that names another BlockMetaCommand
    // (undefined 60): refused, or the step replaced by that block's
    // steps.
    issue("block-nesting", &["reject", "expand"]),
    // Whether a BlockMetaCommand of more than one step is one packet or
    // one for each step (ambiguous 110): refused, a packet for each, as
    // tcs-xtce 0's block API gave its steps, or one joining them all.
    was(
        "block-packets",
        &["reject", "per-step", "joined"],
        &["per-step"],
    ),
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
    // Whether packing a telemetry value from its engineering value takes
    // it back through its type's calibrator to the raw value (undefined
    // 158; the user, 2026-12-24, Q436): refused at run time, where a
    // calibrator the document gives would be inverted, or inverted, as
    // tcs-xtce 0 did, which the pin gives. A document is refused only
    // where constant-changed:runtime-error would invert a calibrator to
    // compare a constant's float or integer initialValue with a packet's
    // value (the user, 2026-12-28). A command's type is read by
    // command-calibrator.
    was("calibrator-inverse", &["reject", "invert"], &["invert"]),
    // A MathOperationCalibrator's ThisParameterOperand (ambiguous 5):
    // refused; the raw value, the calibrator's input, as tcs-xtce 0 read
    // it; or the calibrated value, which in a calibrator is refused as a
    // loop, as the calibrator computes it, and which an XTCE 1.2
    // ParameterToSet's Derivation keeps as XTCE 1.3 reads it, the
    // target's calibrated value (1213-105; the user, 2026-12-28).
    was(
        "calibrator-this",
        &["reject", "raw", "calibrated"],
        &["raw"],
    ),
    // The order of a change alarm's ranges in the inside form
    // (incomplete 29), which ChangeAlarmRangesType gives for the outside
    // form only: refused where an inside one has more than one range, or
    // that order taken for the outside form only, inside ranges nesting
    // as AlarmRangesType says, as tcs-xtce 0 read them.
    was(
        "change-inside-order",
        &["reject", "outside-only"],
        &["outside-only"],
    ),
    // A change per second's spanOfInterestInSamples (contradictory 71):
    // refused, or waited for, as the schema says and tcs-xtce 0 read it.
    // The Element Description's reading, which ignores it, needs
    // spanOfInterestInSeconds, which tcs-xtce doesn't implement.
    was("change-rate-span", &["reject", "samples"], &["samples"]),
    // ChangePerSecondAlarmRanges on a time held as text (undefined
    // 19): refused, the only reading.
    issue("change-rate-text", &["reject"]),
    // A ChangeAlarmRanges of a change per sample with a
    // spanOfInterestInSamples above 1 (contradictory 88): refused, each
    // sample judged by its change since the one that many before it, as
    // the schema says and tcs-xtce 0 read it, that change divided by the
    // span, or only one sample in every that many judged, as the Element
    // Description says.
    was(
        "change-sample-span",
        &["reject", "total", "per-sample", "decimate"],
        &["total"],
    ),
    // A change per second with a spanOfInterestInSeconds (incomplete 30):
    // refused, or the change since the latest sample at least that long
    // before, per second, which needs a processor (see NOT_IMPLEMENTED).
    issue("change-seconds-span", &["reject", "per-second"]),
    // Whether a ChangeAlarmRanges compares the signed change or its
    // absolute value (contradictory 27): refused unless every range is
    // symmetric about zero, the signed change, as tcs-xtce 0 read it, or
    // the absolute value.
    was(
        "change-sign",
        &["reject", "signed", "absolute"],
        &["signed"],
    ),
    // What a change alarm gives a sample with fewer than
    // spanOfInterestInSamples samples before it (incomplete 18): refused,
    // normal, as tcs-xtce 0 read it, or no level at all.
    was(
        "change-too-few",
        &["reject", "normal", "no-level"],
        &["normal"],
    ),
    // What level a change alarm gives a sample between those judged under
    // change-sample-span:decimate (incomplete 19): refused, normal,
    // no level at all, or the level last reported.
    issue(
        "change-unjudged",
        &["reject", "normal", "no-level", "carry-previous"],
    ),
    // An XTCE 1.2 string type's characterWidth (undefined 180; the user,
    // 2026-12-23, Q323, Q353 and Q354), where its encoding can code a
    // character whose code point needs more bits than the width: refused;
    // a hint about the engineering value's size, limiting nothing, as
    // XTCE 1.3 reads it; or a limit on the characters a value may hold,
    // which is not built yet. tcs-xtce 0 didn't read XTCE 1.2.
    issue("character-width-12", &["reject", "hint", "limit"]),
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
    // How the decimal digits of a luhn, verhoeff or damm check digit are
    // held in binary data (undefined 141): refused, the only reading, as
    // no published standard or reference implementation says.
    issue("check-digit", &["reject"]),
    // Who fills in an error check's field when a packet is encoded
    // (undefined 93): refused where the program gives it, in the run-time
    // codec, computed, as tcs-xtce 0 did, or written as the program gives
    // it. Decoding verifies the check under every reading.
    was(
        "check-encode",
        &["reject", "compute", "caller-value"],
        &["compute"],
    ),
    // A checksum field that isn't an uncalibrated unsigned binary integer
    // in whole bytes, most significant bit first (undefined 75): refused,
    // or the check held in the field's raw bits.
    issue("check-field", &["reject", "raw-bits"]),
    // A check from outside a transformed container, on a field inside it,
    // that covers the container's bytes (undefined 74): refused, the only
    // reading so far.
    issue("check-into-transform", &["reject"]),
    // A container's error check with no parameterRef, so that nothing says
    // which field holds its value (undefined 104): refused, or the packet
    // read and written without the check, with a warning, as the XTCE 1.3
    // schema's note on implementations that don't place a check through
    // XTCE allows. tcs-xtce 0 dropped the check without a warning; its pin
    // drops it with one.
    was("check-location", &["reject", "ignore"], &["ignore"]),
    // The order the checks of one ErrorDetectCorrect are computed in,
    // where one's bits hold another's field (undefined 140): refused
    // where the readings may differ, that is, where a check's bits may
    // hold the field of one that doesn't come before it both in the
    // document and in the packet; the document's order, each computed
    // with the fields of those before it filled in; the order of their
    // fields, as tcs-xtce 0 computed them; or each over the data as it
    // is sent.
    was(
        "check-order",
        &["reject", "document-order", "field-order", "as-received"],
        &["field-order"],
    ),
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
    // A CheckWindow without a timeToStartChecking (undefined 144):
    // refused, or checking from the window's origin.
    issue("check-window-start", &["reject", "window-origin"]),
    // What a fixed frame stream's Check does where checkToLockGoodFrames
    // is 0 (incomplete 40; the user, 2026-12-22, Q189): refused; back to
    // Lock at the time of the miss that took the stream there, so that the
    // lock is never lost; or on to Search then. tcs-xtce 0 read 0 as 1,
    // which no reading gives.
    issue(
        "check-zero",
        &["reject", "relock-at-once", "search-at-once"],
    ),
    // What fletcher4 to fletcher32 compute (incomplete 25): refused, or,
    // for fletcher16 and fletcher32 only, RFC 1146's algorithm, A first;
    // the sums modulo 2^k-1, B first, as tcs-xtce 0 computed them and
    // the published values give them; or that with little-endian 16-bit
    // words, as the fletcher crate's Fletcher-32 values are. Nothing
    // defines fletcher4 or fletcher8.
    was(
        "checksum-fletcher",
        &["reject", "a-first", "b-first", "b-first-little-endian"],
        &["b-first"],
    ),
    // A checksum field as an input of a transform algorithm or checksum
    // (undefined 88): refused, or the value received, with encoding
    // refused at run time.
    issue("checksum-input", &["reject", "received"]),
    // A last partial octet of the bits a named checksum covers
    // (undefined 142): refused, the only reading, as no published
    // definition of the checksums says what is done with one.
    issue("checksum-partial-word", &["reject"]),
    // What sum8 to sum32 add (incomplete 24): refused, the octets modulo
    // 2^n, as Jacksum's Sum8 to Sum32 do and tcs-xtce 0 did, or, for
    // sum16 only, RFC 1071's Internet checksum.
    was(
        "checksum-sum",
        &["reject", "octets", "ones-complement"],
        &["octets"],
    ),
    // Which Unix sum command's checksum unix_sum is (ambiguous 115):
    // refused, BSD's, as tcs-xtce 0 read it, or System V's.
    was("checksum-unix-sum", &["reject", "bsd", "sysv"], &["bsd"]),
    // Whether the alarm of a value of a CommandMetaData's parameter type
    // that is set, by a ParameterToSet or by the application to pack it,
    // rather than decoded, is checked (undefined 153): refused; checked
    // each time it is set; or checked only on a decoded value. tcs-xtce 0
    // ignored ParameterToSetList and judged alarms only on unpacking, so
    // the pin gives decode-only.
    was(
        "command-alarm-check",
        &["reject", "on-set", "decode-only"],
        &["decode-only"],
    ),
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
    // A command's condition that compares, by ArgumentInstanceRef, an
    // argument no entry of the command places (undefined 171; the user,
    // 2026-12-26): refused, as tcs-xtce 0 refused it as unsupported; or
    // the value the program gives the argument when it builds the command,
    // which decoding can't know, for an entry's IncludeCondition.
    // `--match-implementation condition-unplaced-argument:yamcs` includes
    // the entry always, as Yamcs skips the IncludeCondition.
    issue("condition-unplaced-argument", &["reject", "argument-value"]),
    // A packet whose value of a parameter whose ParameterProperties give
    // dataSource constant differs from its current value, its
    // initialValue until a current value table keeps another (undefined
    // 176; the user, 2026-12-26): decoding fails, or the packet's value
    // is delivered, as tcs-xtce 0, which never read dataSource, did.
    // `--match-implementation constant-changed:yamcs` delivers it but
    // keeps the first value as the current one, as Yamcs does.
    was(
        "constant-changed",
        &["runtime-error", "update"],
        &["update"],
    ),
    // A parameter whose ParameterProperties give dataSource constant with
    // no initialValue, under constant-changed:runtime-error (undefined
    // 176; the user, 2026-12-26): it has no current value to compare a
    // packet's with until a current value table keeps one, so the
    // document is refused, or the packet's value is delivered unchecked.
    // A `first-packet` reading, checking each packet's value against the
    // first one's, waits for the current value table. tcs-xtce 0, which
    // never read dataSource, checked nothing.
    was(
        "constant-no-initial",
        &["reject", "unchecked"],
        &["unchecked"],
    ),
    // Which way a meta-command's TransmissionConstraint works
    // (contradictory 64): refused; the command held while its condition is
    // true, as the specification and the schema say; or held until it is
    // true, as the Element Description says and Yamcs does. tcs-xtce gives
    // the constraint to the application as data either way, with the
    // reading; tcs-xtce 0 gave it without one, and its model called the
    // condition one "that must hold before the command may be sent", which
    // the pin reads as send-when-true.
    was(
        "constraint-sense",
        &["reject", "block-when-true", "send-when-true"],
        &["send-when-true"],
    ),
    // An XTCE 1.2 container's own bit or byte order, which the documents
    // disagree on (contradictory 2): refused, or of no effect, each entry
    // using its own, as the Green Book says.
    issue("container-order", &["reject", "ignore"]),
    // Which bits of a container its ContainerSegmentRefEntry segments
    // hold when they add up to more than the container (ambiguous 20):
    // refused, or laid from the container's start, the last segment short,
    // or counted back from its end, the first short. A short segment takes
    // only the bits of the container it holds.
    issue(
        "container-segment-bits",
        &["reject", "first-bits", "last-bits"],
    ),
    // Which of an alarm's contexts gives its level (contradictory 82):
    // refused where the readings may differ; the first whose criteria
    // hold, as tcs-xtce 0 read it; the most severe of all that hold; or
    // the first that raises a level, going on to the default.
    was(
        "context-alarms",
        &["reject", "first-active", "most-severe", "fall-through"],
        &["first-active"],
    ),
    // Under context-alarms:fall-through, an in-limits sample while a
    // context whose criteria hold has raised the alarm and waits for its
    // own minConformance samples in limits (incomplete 34): refused where
    // such a context has a minConformance above 1 and another definition
    // follows it; the sample falls through on its own level, as every
    // sample does; or the context, its alarm still raised, judges it.
    issue("context-held-alarm", &["reject", "sample", "alarm-state"]),
    // An encoding with context calibrators and no DefaultCalibrator, where
    // no context matches (undefined 94): refused unless the contexts
    // always match, the raw value as the engineering value, as tcs-xtce 0
    // read it, or the value refused.
    was(
        "context-no-match",
        &["reject", "raw", "runtime-error"],
        &["raw"],
    ),
    // An alarm with context alarms and no DefaultAlarm, where none of the
    // contexts' criteria hold (incomplete 42): refused unless the
    // contexts always match; the level normal, as tcs-xtce 0 gave it; or
    // no level, the sample neither counted nor raising nor clearing an
    // alarm, as Yamcs 5.14.2's ParameterAlarmChecker gives no monitoring
    // result.
    was(
        "context-none-active",
        &["reject", "normal", "no-level"],
        &["normal"],
    ),
    // A context's run of alarm samples while another context applies
    // (undefined 89), which arises only under a count of each context's
    // samples apart, alarm-context-count:count-per-context, not built
    // yet: refused there, the run paused, or started again. pause and
    // reset are in NOT_BUILT until then.
    issue("context-run", &["reject", "pause", "reset"]),
    was(
        "crc-direction",
        &["reject", "cancel", "reflect-once", "direction-wins"],
        &["cancel"],
    ),
    // A CRC's InitRemainder (ambiguous 21): refused where it isn't zero,
    // as only there do the readings differ; the value the direct register
    // starts from, as tcs-xtce 0 read it; or the augmented register's.
    was(
        "crc-init",
        &["reject", "direct-register", "augmented-register"],
        &["direct-register"],
    ),
    // Bits above a CRC's width set in its Polynomial, InitRemainder or
    // FinalXOR (incomplete 26): refused, or, for the Polynomial's bit
    // `width` only, the x^width term, dropped, as crcmod writes
    // polynomials. tcs-xtce 0 cut every such bit off, which nothing
    // defines.
    issue("crc-parameter-bits", &["reject", "full-polynomial"]),
    // The level a CustomAlarm raises, its algorithm returning a boolean
    // (undefined 42): refused, or the level the application's hook
    // returns, 0 to 5, as tcs-xtce 0 read it.
    was(
        "custom-alarm-level",
        &["reject", "hook-level"],
        &["hook-level"],
    ),
    // A CustomStream whose pcmType isn't NRZL or whose inverted is true
    // (undefined 187; the user, Q-349-1): XTCE doesn't say whether they
    // describe the stream's input, before its DecodingAlgorithm, or its
    // output, and no reading has yet been found reasonable, so refused, the
    // only resolution. tcs-xtce 0 ignored them, passing the bytes to the
    // DecodingAlgorithm as they came, which no reading gives, so tcsxtce-0
    // refuses too.
    issue("custom-stream-line-code", &["reject"]),
    // What a CRC's reflectData="true" does to its data (ambiguous 11):
    // refused, the bits of each byte reflected, as the usual model of
    // CRCs and tcs-xtce 0 read it, or the data taken as little-endian
    // words, as the three below say.
    was(
        "data-reflect",
        &["reject", "reflect-bits", "little-endian"],
        &["reflect-bits"],
    ),
    // Under data-reflect:little-endian, how a CRC's direction goes with
    // its data's byte order (incomplete 23): refused, or the bytes put in
    // order first and the direction then taken as written.
    issue("data-reflect-direction", &["reject", "independent"]),
    // Under data-reflect:little-endian, what is done with bits that don't
    // fill a word (incomplete 23): refused, when the document is read if
    // the bits covered are fixed and otherwise when the packet is;
    // padded with zeros before or after them; or taken as they come.
    issue(
        "data-reflect-tail",
        &["reject", "pad-front", "pad-back", "leave"],
    ),
    // Under data-reflect:little-endian, the words whose bytes are put in
    // order (incomplete 23): refused, the CRC's width, or the whole of
    // the data covered.
    issue("data-reflect-word", &["reject", "crc-width", "whole-data"]),
    // An alarm or ValidityCondition of a packet's parameter that reads,
    // from the current value table, a parameter an algorithm computes
    // (undefined 185; docs/cvt-design.rst, O6): refused; the algorithms
    // run first and their outputs judged with the packet's values; or
    // judged with the outputs earlier packets gave, the algorithms run
    // after, as Yamcs orders it. Only reject is implemented: the others
    // need a processor that runs algorithms.
    issue(
        "derivation-order",
        &["reject", "after-derivation", "before-derivation"],
    ),
    // What a derived container's own ErrorDetectCorrect covers where the
    // container has no transform algorithms of its own and inherits at
    // least one entry (undefined 159; the user, 2026-12-25): refused, or
    // the whole packet, or the whole included container, from its start,
    // inherited entries and all, as tcs-xtce 0 read it.
    was(
        "derived-check-span",
        &["reject", "whole-packet"],
        &["whole-packet"],
    ),
    // Under base-type-merge:table-rules, a derived type's data encoding
    // that differs from its base type's, apart from its calibrators and
    // transform algorithms, or that it gives where its base type has none
    // (contradictory 9): refused, or ignored, its base type's used, as
    // tcs-xtce 0 read one that differs; tcs-xtce 0 refused one where its
    // base type has none, which the pin still does.
    was("derived-encoding", &["reject", "keep-base"], &["keep-base"]),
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
    // Which entries a derived container's transform algorithms cover
    // where it inherits at least one entry, or, abstract and included,
    // has derived containers matched after it (undefined 160; the user,
    // 2026-12-25, Q459 and Q465-Q469): refused; its own entries only, the
    // inherited ones and the derived arms read as they stand, the pin's
    // reading everywhere; or the whole container, only for one a
    // ContainerRefEntry includes. tcs-xtce 0 read a packet's as its own
    // entries and an included container's as the whole container.
    was(
        "derived-transform-span",
        &["reject", "own-entries", "whole-container"],
        &["own-entries"],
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
    // with a FloatDataEncoding and no calibrator (undefined 65): refused,
    // the only reading.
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
    // A VariableFrameStream's flag (undefined 29; the user, Q-349-2):
    // refused, or flagSizeInBits ones (or zeros) with a bit of the other
    // kind on each side, and a bit of the other kind stuffed after
    // flagSizeInBits - 1 in a row, as HDLC's is and as tcs-xtce 0 read it,
    // the only reading found reasonable.
    was("flag-pattern", &["reject", "hdlc"], &["hdlc"]),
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
    // A float type's sizeInBits, written or left to its default of 32,
    // narrower than what it may have to hold (ambiguous 25), which the
    // schema calls a hint and the Element Description says should be at
    // least the encoding's size: refused where the readings differ; the
    // encoding or calibration deciding, as tcs-xtce 0 read it; or the
    // size real, values rounded to it and one beyond its range refused.
    was(
        "float-type-size",
        &["reject", "encoding-size", "type-size"],
        &["encoding-size"],
    ),
    // A CommandContainer of a meta-command without a BaseMetaCommand that
    // extends another meta-command's CommandContainer (undefined 73):
    // refused, or its arguments taken as the extending meta-command's.
    issue("foreign-command-container", &["reject", "own-arguments"]),
    // A criterion or IncludeCondition on a value the packet decodes after
    // it (contradictory 79): refused; or, for a derived container's
    // criteria on its own entries (contradictory 17) only, those entries
    // decoded first and the criteria tested then; or, for a command
    // argument's IncludeCondition on an argument whose entry comes later
    // only, the value the program gives tested when the command is built,
    // and decoding such a command refused. A telemetry IncludeCondition,
    // an IndirectParameterRefEntry and a lookup's criteria are refused
    // under all three.
    issue(
        "forward-condition",
        &["reject", "decode-then-test", "given-value"],
    ),
    // Which frames a fixed frame stream gives (undefined 188; the user,
    // 2026-12-22, Q-185-2 and Q189), XTCE saying only that the frames in
    // Lock are good: refused at run time, at the input that would complete
    // a frame whose pattern was found outside Lock; only the frames found
    // in Lock; or those and the frame whose pattern takes the stream into
    // Lock. tcs-xtce 0 gave also the frame before the locking one, which
    // no reading gives.
    issue(
        "frames-given",
        &["reject", "locked-only", "from-locking-frame"],
    ),
    // An input of a checksum's, transform's, inversion's or stream's
    // algorithm, or a MathOperationCalibrator's operand, decoded after the
    // algorithm or calibrator runs (undefined 85): refused, the only
    // reading, as it has no value yet.
    issue("hook-input-order", &["reject"]),
    // A container's non-zero idlePattern where it may have bits no entry
    // occupies (contradictory 21): refused, as the schema puts the
    // pattern in those bits; or the pattern of a whole idle container,
    // as the Element Description says and tcs-xtce 0 read it, which a
    // packet codec never makes, leaving the bits zero.
    was(
        "idle-pattern",
        &["reject", "whole-container"],
        &["whole-container"],
    ),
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
    // Whether a parameter's initialValue is one of the values a negative
    // instance read from the current value table counts back over
    // (undefined 37; docs/cvt-design.rst, O4): refused; the first value
    // recorded, as Yamcs reads it; or not counted, only values recorded
    // after the table is made counting.
    issue("initial-in-history", &["reject", "counts", "not-counted"]),
    // A ParameterInstanceRef's negative instance (undefined 90), an
    // earlier value of the parameter in the same packet: refused where the
    // readings pick different values; counted back from the latest value
    // decoded, as tcs-xtce 0 read it; or counted back from instance 0,
    // wherever instance-zero puts it. A history of values across packets
    // is planned.
    was(
        "instance-past",
        &["reject", "from-latest", "from-instance-zero"],
        &["from-latest"],
    ),
    was(
        "instance-zero",
        &["reject", "last", "first-in-packet"],
        &["last"],
    ),
    // An integer constant with a 0x, 0o or 0b prefix (contradictory 46),
    // which XTCE 1.2 allows and XTCE 1.3, "base 10 form", doesn't:
    // refused, or read in the prefix's base, as tcs-xtce 0 read it.
    was("integer-prefix", &["reject", "prefixed"], &["prefixed"]),
    // An Interlock's verificationProgressPercentage with
    // verificationToWaitFor queued (contradictory 93), which the schema
    // allows though a percentage complete is the ExecutionVerifier's alone:
    // refused, the only reading, as a queued command has no progress to
    // measure (the user, 2026-12-22, suite Q98). tcs-xtce 0 took it as
    // given, which no reading gives, so tcsxtce-0 refuses it too.
    issue("interlock-progress-queued", &["reject"]),
    // Which SpaceSystem an inherited Interlock without scopeToSpaceSystem
    // holds back (undefined 58): refused where the base is in another
    // SpaceSystem, or the base's or the derived command's.
    issue("interlock-scope", &["reject", "defining", "issuing"]),
    // What a stream's inverted and its AutoInvert invert (undefined 29;
    // the user, Q192): refused where the readings differ, a line code
    // that decodes a bit from a change of level with inverted="true" or
    // an AutoInvert; the levels before decoding; or the decoded bits.
    // tcs-xtce 0 inverted the levels for inverted and the bits for
    // AutoInvert, a mix no reading names, so tcsxtce-0 takes reject.
    issue("invert-target", &["reject", "levels", "decoded-bits"]),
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
    // A condition on a parameter that an entry before it holds, which
    // the packet leaves out, such as an entry whose IncludeCondition
    // doesn't hold (undefined 37; docs/cvt-design.rst, O7): refused; the
    // packet's value absent, which absent-compare reads, as tcs-xtce 0
    // read it; or the current value table's, the value from the last
    // packet that held it, as Yamcs reads it.
    was(
        "left-out-read",
        &["reject", "absent", "last-value"],
        &["absent"],
    ),
    // A value taken through a MathOperationCalibrator the other way, from
    // its engineering value to its raw value, as encoding a telemetry
    // value does (undefined 151): refused at run time, the only reading
    // so far, as XTCE never says how to invert one. No document is
    // refused, as only packing a value from its engineering value meets
    // it.
    issue("math-calibrator-inverse", &["reject"]),
    // An initialValue on a member of an XTCE 1.2 argument's aggregate type,
    // where 1.2 says a member's initialValue gives parameters' initial
    // values (undefined 181; the user, 2026-12-22, Q214): refused, or the
    // argument's initial value, as for a parameter, as XTCE 1.3 says.
    issue("member-initial-argument-12", &["reject", "applied"]),
    // A message whose container has a BaseContainer (contradictory 60):
    // refused where the readings differ, or with the base's entries, as
    // tcs-xtce 0 read it.
    was(
        "message-container",
        &["reject", "with-base"],
        &["with-base"],
    ),
    // Where the values a message's MatchCriteria compare are, among
    // messages whose containers differ (incomplete 21): refused where a
    // compared parameter isn't at one place in a base the containers all
    // share; in each message's own container, tried in turn, as tcs-xtce 0
    // read it; or only in such a shared base, refusing the document
    // otherwise.
    was(
        "message-match-layout",
        &["reject", "each-candidate", "shared-base"],
        &["each-candidate"],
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
    // A terminated string whose size another value gives, by a
    // DynamicValue or a DiscreteLookupList, with no terminator within
    // that size (undefined 102): refused at run time, in decoding and in
    // encoding a value that leaves no room for one, or the string taken
    // to the end of the size, as tcs-xtce 0 read it. No reject: only a
    // packet or value without the terminator relies on the point.
    was(
        "missing-terminator",
        &["runtime-error", "fill-allocation"],
        &["fill-allocation"],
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
    // Whether the values between the bounds of an AlarmMultiRanges range
    // of the outside form are normal, as the schema draws that form, or in
    // no range, which it calls non-normal (ambiguous 26): refused where
    // no other range covers such a value the type can have; normal; or in
    // no range, at the level multi-range-outside chooses, as tcs-xtce 0
    // read it.
    was(
        "multi-range-inside",
        &["reject", "normal-inside", "unspecified-inside"],
        &["unspecified-inside"],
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
    // A negative TransmissionConstraint timeOut or
    // ParameterToSuspendAlarmsOn suspenseTime (incomplete 37), which
    // xs:duration allows and nothing gives a meaning: refused, the only
    // reading (the user, 2026-12-22, suite Q160). tcs-xtce 0 took it as
    // given, which no reading gives, so tcsxtce-0 refuses it too.
    issue("negative-duration", &["reject"]),
    issue("negative-size", &["reject", "rest-of-packet"]),
    // A NextContainer in a SequenceContainer's RestrictionCriteria
    // (contradictory 18), which leaves unsaid which packet must follow and
    // what happens when another does: refused, or the container decoded
    // only when asked for by name, never through its base, as tcs-xtce 0
    // read it.
    was(
        "next-container",
        &["reject", "direct-only"],
        &["direct-only"],
    ),
    // A nextEntry location for an entry whose size only decoding it tells
    // (undefined 55): refused, or read after the entry before it.
    issue("next-self-sized", &["reject", "after-previous"]),
    // A type without a data encoding that a packet lays out
    // (incomplete 3): refused, the only reading.
    issue("no-encoding", &["reject"]),
    // A parameter read before any value of it has been received
    // (undefined 129), in each context that may read one: another
    // parameter's AlarmConditions or CustomAlarm, a custom criterion, a
    // TransmissionConstraint's condition, an algorithm's input (a
    // periodic trigger's too), a ContextSignificance's condition and a
    // TimeAssociation's time. A value withheld under --resolve-open
    // validity-effect is a value that isn't there: reject refuses an
    // alarm or a custom criterion given one. tcs-xtce evaluates none of
    // the other contexts, so reject refuses nothing there yet; the other
    // readings, which need a processor or aren't built yet, are refused
    // as not implemented (see NOT_IMPLEMENTED).
    issue(
        "no-value-yet-alarm",
        &["reject", "not-evaluated", "false", "true", "wait"],
    ),
    issue(
        "no-value-yet-constraint",
        &["reject", "not-evaluated", "false", "true", "wait"],
    ),
    // A parameter read before any value of it has been received
    // (undefined 129), by an alarm's ContextMatch that reads it from the
    // current value table (undefined 168; docs/cvt-design.rst, O2): a
    // parameter with no initialValue that no packet has given yet.
    // Refused; no alarm context judged, so the sample has no alarm level;
    // the ContextMatch not holding; or holding. A wait doesn't fit, as
    // the sample's level can't wait for a later packet.
    issue(
        "no-value-yet-context",
        &["reject", "not-evaluated", "false", "true"],
    ),
    issue(
        "no-value-yet-criterion",
        &["reject", "not-evaluated", "false", "true", "wait"],
    ),
    // A parameter read before any value of it has been received
    // (undefined 129), by a condition read as a packet is decoded or
    // encoded -- an entry's IncludeCondition, a RestrictionCriteria, a
    // context calibrator's ContextMatch or a DiscreteLookup's criteria --
    // that reads it from the current value table (undefined 168;
    // docs/cvt-design.rst, O2). Refused; the comparison not holding, as
    // Yamcs reads it; holding; or the packet failing, naming the
    // parameter. A wait doesn't fit: decoding can't wait for a later
    // packet.
    issue(
        "no-value-yet-decode",
        &["reject", "false", "true", "packet-error"],
    ),
    issue(
        "no-value-yet-input",
        &["reject", "not-evaluated", "false", "true", "wait"],
    ),
    issue(
        "no-value-yet-significance",
        &["reject", "not-evaluated", "false", "true", "wait"],
    ),
    issue(
        "no-value-yet-time",
        &["reject", "not-evaluated", "false", "true", "wait"],
    ),
    // A parameter read before any value of it has been received
    // (undefined 129), by a parameter's ValidityCondition that reads it
    // from the current value table (undefined 168): refused; the
    // validity left unjudged; the condition not holding, so the value is
    // invalid; or holding, so it is valid.
    issue(
        "no-value-yet-validity",
        &["reject", "not-evaluated", "false", "true"],
    ),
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
    // What a NUL is when string-fixed-padding:strip-nul ends a UTF-16 or
    // UTF-32 string at one (ambiguous 108): refused, or a whole zero
    // character aligned to the code units, as tcs-xtce 0's fixed-string:zero
    // took it.
    was(
        "nul-width",
        &["reject", "whole-character"],
        &["whole-character"],
    ),
    // Scientific and engineering notation in a ToString's NumberFormat
    // (undefined 125): refused where a type has either, or written as
    // Java's DecimalFormat writes it, as 1.23E4.
    issue("number-format-exponent", &["reject", "e-notation"]),
    // A negative value shown in a hexadecimal, octal or binary numberBase
    // by its type's ToString (incomplete 11): refused where the type can
    // have one, its sign and magnitude, or its two's complement at the
    // size of the type's integer encoding.
    issue(
        "number-format-negative",
        &["reject", "sign-magnitude", "twos-complement"],
    ),
    // A zero integer part where a ToString's NumberFormat has a
    // minimumIntegerDigits of 0 (incomplete 14): refused where the type
    // can have one, or no integer digit shown, as .5, and 0 for zero.
    issue("number-format-no-integer", &["reject", "bare-fraction"]),
    // More integer digits than a ToString's NumberFormat's
    // maximumIntegerDigits allows (incomplete 13): refused where the type
    // can have them, refused where such a value is shown, or every digit
    // shown; none is ever dropped.
    issue(
        "number-format-overflow",
        &["reject", "value-error", "all-digits"],
    ),
    // A value with more fraction digits than its type's ToString's
    // maximumFractionDigits allows (incomplete 11): refused where the type
    // can have one, or rounded half to even, half towards positive
    // infinity, or towards zero.
    issue(
        "number-format-rounding",
        &["reject", "half-even", "half-up", "truncate"],
    ),
    // The characters a ToString's NumberFormat's text uses that XTCE
    // leaves to the locale or doesn't give (undefined 124): the
    // fraction's separator, the thousands groups, NaN and the infinities,
    // the letters of hexadecimal digits and any mark of a base other than
    // 10. Refused where a type's text can show one, or a period, a comma
    // every three digits, NaN, INF and -INF, a to f and no mark.
    issue("number-format-symbols", &["reject", "period-comma-lower"]),
    // The prefix and suffix of a negative value shown as its two's
    // complement (incomplete 15): refused where its format has any, or
    // none shown.
    issue("number-format-twos-affixes", &["reject", "digits-only"]),
    // The size a negative value's two's complement is taken at, for a
    // type without an integer encoding, or with a calibrator (incomplete
    // 16): refused, or the type's own sizeInBits.
    issue("number-format-twos-size", &["reject", "type-size"]),
    // The fraction digits of a value where a ToString's NumberFormat has
    // no maximumFractionDigits (ambiguous 103): refused where the type
    // can have a fraction, or the fewest digits that read back as the
    // same double.
    issue("number-format-unbounded", &["reject", "shortest"]),
    // The prefix and suffix of zero and of negative zero (undefined 126):
    // refused where the type can be zero and its format has a positive
    // prefix or suffix, or zero with the positive ones and negative zero
    // with the negative ones.
    issue("number-format-zero", &["reject", "by-sign"]),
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
    // A container entry that places a parameter whose ParameterProperties
    // give dataSource derived, local or ground (undefined 170; the user,
    // 2026-12-26): refused, or decoded and encoded from the packet as a
    // telemetered parameter is, as tcs-xtce 0, which never read
    // dataSource, did. A constant is telemetered, as the Green Book says,
    // and no part of it. `--match-implementation packet-data-source:yamcs`
    // takes a ground parameter as telemetered, as Yamcs does.
    was(
        "packet-data-source",
        &["reject", "decode-as-telemetered"],
        &["decode-as-telemetered"],
    ),
    // A ParameterSet's ParameterRef, which includes a parameter defined
    // in another SpaceSystem (undefined 69): refused where a name finds a
    // parameter only by way of one; the parameter found under its own
    // name in the ParameterRef's SpaceSystem too; or no effect on names,
    // as tcs-xtce 0, which skipped one, read it.
    was(
        "parameter-set-ref",
        &["reject", "also-here", "ignore"],
        &["ignore"],
    ),
    // How a meta-command's parameters to set combine with its base's
    // (contradictory 75): refused where both give some; in the
    // specification's appended order, a derived command's entry for a
    // parameter a base sets taking the base's place or going after all
    // the base's; or in the Element Description's prefixed order. Under
    // every reading the derived command's entry overrides the base's for
    // the same parameter, as the Element Description's Table 4-20 says.
    issue(
        "parameter-to-set-inheritance",
        &[
            "reject",
            "base-first-in-place",
            "base-first-moved",
            "own-first-replace",
        ],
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
    // bytes reversed, filling each octet from its least significant bit,
    // as C bit fields are on a little-endian machine, or groups of 8 bits
    // from its start, each most significant bit first, the least
    // significant group first, as partial-bit-order:octet-groups reads a
    // leastSignificantBitFirst one.
    issue(
        "partial-byte-order",
        &[
            "reject",
            "padded-bytes-reversed",
            "lsb-first-fill",
            "octet-groups",
        ],
    ),
    // A relative path not found from the SpaceSystem its reference is in
    // (undefined 91): looked for from each enclosing SpaceSystem in turn,
    // as Yamcs does, the default by the user's decision; naming only what
    // it points to, as tcs-xtce 0 read it and the Element Description
    // says; or refused where it is found from an enclosing one. One of
    // REJECT_NOT_DEFAULT.
    was("path-scope", &["upward", "exact", "reject"], &["exact"]),
    // A reference of ExpandedNameReferenceWithPathType with an index or
    // a member after a name of one character, such as a[1] (contradictory
    // 89): refused, as the type's pattern does, or taken, as its
    // annotation and tcs-xtce 0 do.
    was("path-short-name", &["reject", "any-name"], &["any-name"]),
    // A ChangeAlarmRanges percentage change whose earlier sample is
    // negative (incomplete 22): refused, the change divided by the
    // sample's absolute value, as tcs-xtce 0 read it, or by the signed
    // sample.
    was(
        "percent-change-baseline-negative",
        &["reject", "absolute", "signed"],
        &["absolute"],
    ),
    // A ChangeAlarmRanges percentage change whose earlier sample is 0
    // (incomplete 22): refused; an error, as tcs-xtce 0 read it -- the
    // monitor reports PercentOfZero naming the value (the first, when
    // more can't be judged), that sample has no level and is recorded
    // but not counted toward minViolations, and the packet's other
    // values are still judged (Q394, Q404); the change ranges raising
    // nothing; or an infinite change, signed as the change is, and 0 for
    // no change.
    was(
        "percent-change-baseline-zero",
        &["reject", "error", "no-alarm", "infinite"],
        &["error"],
    ),
    // An OnPeriodicRateTrigger whose fireRateInSeconds is 0, negative,
    // NaN or INF (incomplete 38), which xs:double allows and nothing gives
    // a meaning: refused, the only reading (the user, 2026-12-22, suite
    // Q141). tcs-xtce 0 ignored periodic triggers, which no reading gives,
    // so tcsxtce-0 refuses it too.
    issue("periodic-rate-value", &["reject"]),
    // Two or more of a PolynomialCalibrator's Terms with one exponent
    // (contradictory 86): refused; accumulated, every one counted so that
    // their coefficients add, as tcs-xtce 0 and space_packet_parser read
    // it; or overridden, a later one replacing an earlier one, as Yamcs
    // and COSMOS read it. A term's power is always its exponent.
    was(
        "polynomial-terms",
        &["reject", "accumulate", "override"],
        &["accumulate"],
    ),
    // An Interlock's verificationProgressPercentage with a stage other than
    // queued or executing (contradictory 67): refused, or taken with a
    // warning, as tcs-xtce 0 read it.
    was("progress-stage", &["reject", "as-given"], &["as-given"]),
    was("range-form", &["reject", "outside", "inside"], &["outside"]),
    // A container's DefaultRateInStream or RateInStream whose
    // minimumValue is above its maximumValue (incomplete 39), as the
    // Element Description's own example has: refused, the only reading, as
    // every rate would be both too low and too high (the user, 2026-12-22,
    // suite Q202). tcs-xtce 0 ignored the rates, which no reading gives,
    // so tcsxtce-0 refuses it too.
    issue("rate-bounds-order", &["reject"]),
    // A comparison of the raw value of a parameter whose type has no data
    // encoding (incomplete 31): refused, or its calibrated value compared
    // as its raw value, since without an encoding nothing converts it.
    issue("raw-no-encoding", &["reject", "calibrated-as-raw"]),
    // A comparison that reads, from the current value table, the raw
    // value of a parameter whose raw value differs from its value, which
    // a value no packet gave has none of until something encodes it
    // (incomplete 35; docs/cvt-design.rst, O5): refused; worked out as
    // packing would; or read as no value yet, which the condition's
    // no-value-yet- point decides, as Yamcs comes out.
    issue("raw-of-unencoded", &["reject", "encode", "no-value"]),
    // A comparison of the raw value of a number held as text
    // (undefined 19): refused, or the raw value read as the number.
    issue("raw-text", &["reject", "number"]),
    // A readOnly parameter set by a ParameterToSet, a meta-command's own
    // or a base's (incomplete 28): refused, the only reading, as the user
    // decided (2026-12-25, Q473) that no other is reasonable, since the
    // XTCE 1.3 schema's annotation of readOnly makes such a parameter
    // non-settable by anything that doesn't represent its data source,
    // and a ParameterToSet doesn't.
    issue("read-only-set", &["reject"]),
    // What a CRC's reflectRemainder="true" does to its remainder
    // (ambiguous 109): refused on a CRC of 2 bits or more, where the
    // readings differ; its bits reversed, as tcs-xtce 0 read it; or its
    // bytes swapped, refused on a CRC that isn't whole bytes.
    was(
        "remainder-reflect",
        &["reject", "bit-reflect", "byte-swap"],
        &["bit-reflect"],
    ),
    // Which copy of an entry with a RepeatEntry a location back from its
    // container's end or from the next entry places (undefined 177):
    // refused where the count can be above 1; the last, the copies with
    // the gaps between them ending there, as tcs-xtce 0 read it; or the
    // first, the others following it.
    was(
        "repeat-back-location",
        &["reject", "last-copy", "first-copy"],
        &["last-copy"],
    ),
    was(
        "repeat-count",
        &["reject", "count-all", "count-extra"],
        &["count-all"],
    ),
    // Whether encoding the copies of an entry with a RepeatEntry takes a
    // value for each copy or one value for them all (ambiguous 107):
    // refused where the count can be above 1; a value for each copy, as
    // tcs-xtce 0 read it; or one value, written into every copy.
    was(
        "repeat-encode",
        &["reject", "each-copy", "same-value"],
        &["each-copy"],
    ),
    // A repeated parameter's or argument's initialValue, or those of a
    // repeated included container's values (undefined 64): refused, or
    // every copy starting with them.
    issue("repeat-initial", &["reject", "each"]),
    // An XTCE 1.2 RepeatEntry with no Offset, to which 1.2 gives no
    // default (undefined 182; the user, 2026-12-22, Q214): refused, or the
    // copies with no gap between them, XTCE 1.3's default of 0.
    issue("repeat-offset-12", &["reject", "contiguous"]),
    // A check in a repeated container (undefined 31): refused, or each
    // copy's check covering that copy.
    issue("repeated-check", &["reject", "each-copy"]),
    // A RepeatEntry on a checksum field (undefined 31): refused, the only
    // reading so far.
    issue("repeated-check-field", &["reject"]),
    // What an Interlock or an alarm suspension waiting for a stage, or a
    // parameter to set at it (the user, 2026-12-31, Q-asv-2), does when
    // the command is sent with argument values that every verifier of
    // the stage leaves out by its ArgumentRestrictionList, which arises
    // under verifier-restricted:present-always (undefined 157; the user,
    // 2026-12-25, Q471): refused; the stage never reached, the wait
    // ending only at its timeout as a failure; or the stage taken as
    // reached, and the wait released, at that timeout. never-reached and
    // released-at-timeout need a report field through the bridges, not
    // designed yet, and are in NOT_BUILT until then.
    issue(
        "restricted-stage-empty",
        &["reject", "never-reached", "released-at-timeout"],
    ),
    // Encoding a container whose RestrictionCriteria, its own or a base's
    // or an included container's, fix a value the program leaves unset
    // (incomplete 7): refused, the value filled in, as tcs-xtce 0 did, or
    // refused as not given. Only the run-time codec meets it: generated
    // code writes each such value as a constant, under every reading.
    was(
        "restriction-encode",
        &["reject", "fill-missing", "must-give"],
        &["fill-missing"],
    ),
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
    // SpaceSystem the search looks in itself matches, or a relative
    // path's first step that only the name of the SpaceSystem it is
    // written in matches (undefined 86): refused as unsupported where the
    // readings differ, or that SpaceSystem, counted as a node of the tree
    // searched. tcs-xtce 0 left the reference unresolved, an issue in the
    // document, and the path to path-scope, which the pin tcsxtce-0 still
    // gives.
    issue("self-name", &["reject", "includes-self"]),
    // The order of a meta-command's transmission constraints where more
    // than one meta-command along its chain gives some (contradictory
    // 90): refused; its own first, then each base's in turn, as the
    // Element Description's Table 4-20 says and tcs-xtce 0 read it; or
    // each base's first, the furthest base's first, as the schema says.
    // An Interlock and alarm suspensions, which only the Element
    // Description says how to inherit (undefined 57), are inherited as it
    // says under every reading.
    was(
        "sending-inheritance",
        &["reject", "inherit", "base-first"],
        &["inherit"],
    ),
    // An XTCE 1.2 ParameterToSet's Derivation, which 1.2 can give only as
    // a TriggeredMathOperationType, with a TriggerSet and an
    // outputParameterRef that mean nothing there (undefined 183; the
    // user, 2026-12-23, Q370): refused, or the expression evaluated when
    // the ParameterToSet is made and set into its parameter alone, the
    // two ignored.
    issue("set-derivation-12", &["reject", "ignore-trigger"]),
    // When a ParameterToSet with setOnVerification "failed" is made
    // (undefined 154; the user, 2026-12-22, Q208, and 2026-12-24, Q417):
    // refused, or made only when the command's FailedVerifier passes.
    // A third reading, any-failure, made whenever the command's
    // verification ends failed, is to come with end-on-timeout's fails
    // reading, on which it rests. The point is reached by every such
    // ParameterToSet; one on a command without a FailedVerifier reaches
    // set-on-failed-unverified as well.
    issue("set-on-failed", &["reject", "failed-verifier"]),
    // A ParameterToSet with setOnVerification "failed" on a command with
    // no FailedVerifier, its bases' included (undefined 155; the user,
    // 2026-12-22, Q211): refused, never made, or made at the command's
    // release, as the Element Description's assumption that a missing
    // verifier's stage is reached reads, and not again if the command
    // then fails (Q250).
    issue("set-on-failed-unverified", &["reject", "never", "assumed"]),
    // A VariableFrameStream's flag of fewer than 2 bits (undefined 29):
    // refused, the only reading.
    issue("short-flag", &["reject"]),
    // What an uncalibrated integer type's signed does where it disagrees
    // with its encoding (contradictory 54): nothing, the value being the
    // encoding's, as the schema says and tcs-xtce 0 did; refused; or the
    // bits read as the type's sign says. One of REJECT_NOT_DEFAULT.
    was(
        "signed-encoding",
        &["keep-raw", "reject", "wrap"],
        &["keep-raw"],
    ),
    // A 1-bit signed integer (undefined 21): refused, a two's complement
    // one as 0 or -1, or each encoding's own arithmetic.
    issue("signed-one-bit", &["reject", "twos", "arithmetic"]),
    // Whether sending a command with a significance waits for someone to
    // confirm it (contradictory 91): refused on a meta-command with one, or
    // reported as required, as the Element Description says, or as left
    // to the commanding system, as the specification says.
    issue(
        "significance-confirm",
        &["reject", "confirm-required", "confirm-optional"],
    ),
    // A size or count from a value with an IncludeCondition (undefined
    // 72): refused, or decoding and encoding failing with Missing when the
    // value is absent.
    issue("size-absent", &["reject", "runtime-error"]),
    // Entries that may run past a container's BinaryEncoding/SizeInBits
    // (incomplete 36; the user's decision Q-178-1, 2026-12-30): refused
    // where they may, or decoding and encoding failing with BadSize
    // where they do, as tcs-xtce 0 did, or the size a floor that longer
    // entries extend.
    was(
        "size-overrun",
        &["reject", "runtime-error", "entries-win"],
        &["runtime-error"],
    ),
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
    // Spline points out of increasing raw order, or two at one raw value
    // (undefined 118): refused; sorted by raw value, each point's order
    // moving with it, two at one raw value refused, as tcs-xtce 0 read
    // it; or sorted so, the later of two at one raw value applying from
    // that value on (step), or applying only above it, the earlier giving
    // the value at it (step-above), which --match-implementation
    // spline-point-order:yamcs gives too.
    was(
        "spline-point-order",
        &["reject", "sort", "step", "step-above"],
        &["sort"],
    ),
    // A MathOperation that leaves more than one value on its stack
    // (undefined 131): refused, or the value on top. One that leaves none,
    // or whose operator finds too few operands, is invalid.
    issue("stack-result", &["reject", "top"]),
    // An Interlock or an alarm suspension waiting for a stage no verifier
    // of the meta-command checks, or a parameter to set at one on a
    // meta-command with some verifiers (incomplete 12; the user,
    // 2026-12-27, Q-180-1): refused, or the stage taken as reached when
    // the stage before it is, as tcs-xtce 0 took it, by analogy with the
    // Element Description, which takes it as completed for a parameter to
    // set but doesn't say when.
    was(
        "stage-without-verifier",
        &["reject", "assumed"],
        &["assumed"],
    ),
    // Whether an NRZ-M or NRZ-S stream whose levels are inverted, by its
    // inverted or its AutoInvert under invert-target:levels, inverts its
    // starting level too (undefined 184; the user, Q-337-2): refused, the
    // starting level 0 after the inversion, or 0 as the line gives it,
    // inverted with the other levels. tcs-xtce 0 inverted the levels for
    // inverted from a start of 0 after the inversion, so tcsxtce-0 takes
    // after-inversion; it also takes invert-target:reject, which refuses
    // such a stream first.
    was(
        "start-level",
        &["reject", "after-inversion", "before-inversion"],
        &["after-inversion"],
    ),
    // The level an NRZ-M or NRZ-S stream's first bit is decoded against
    // (undefined 29; the user, Q-349-2): refused, 0, as tcs-xtce 0 read
    // it, or 1. Whether inverting the levels inverts it is start-level's.
    was("start-level-value", &["reject", "zero", "one"], &["zero"]),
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
    // (ambiguous 10): refused where checkToLockGoodFrames is above 1,
    // the only place the readings differ (the user, 2026-12-23, Q282);
    // or, as tcs-xtce 0 read Check, that many good markers in a row, a
    // miss in Verify or Check going back to Search. Verify counts only
    // its own markers, after Search's (the user, 2026-12-30,
    // Q-frames-1), where tcs-xtce 0 counted Search's too.
    was("sync-check", &["reject", "consecutive"], &["consecutive"]),
    // A SyncPattern whose pattern holds more than patternLengthInBits,
    // such as the Element Description's 1ACFFC1D with a length of 8
    // (contradictory 43): refused, or truncated from the left, as the
    // schema says and tcs-xtce 0 read it.
    was(
        "sync-pattern-length",
        &["reject", "truncate-left"],
        &["truncate-left"],
    ),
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
    // A packet longer than its container (undefined 92): decoding a whole
    // packet fails where bytes go on after it, or they are ignored, as
    // tcs-xtce 0 did. No reject: any document can meet such a packet.
    was(
        "trailing-data",
        &["runtime-error", "ignore-trailing"],
        &["ignore-trailing"],
    ),
    // Transformed binary data with bitOrder
    // leastSignificantBitFirst (undefined 30): refused, the only reading.
    issue("transform-bit-order", &["reject"]),
    // Transformed binary data that isn't whole bytes (undefined 30):
    // refused, the only reading.
    issue("transform-bits", &["reject"]),
    // An ErrorDetectCorrect check of a transformed container (undefined
    // 27): refused, or its bytes before the transform, as tcs-xtce 0
    // read it by default. A base container's check whose field is
    // outside a derived container's entries transformed on their own,
    // but whose bits run into them (the user, 2026-12-25, Q470): refused,
    // or the bytes as sent, after the transform, which the pin gives, as
    // tcs-xtce 0 read a packet's. `before` reads only the first, `after`
    // only the second; a reading of the second before the transform
    // would keep two copies of the bytes, as undefined 74's would.
    was(
        "transform-check",
        &["reject", "before", "after"],
        &["before"],
    ),
    // A transformed container whose SizeInBits isn't whole bytes, or an
    // included one without a SizeInBits (undefined 30): refused, the only
    // reading so far.
    issue("transform-size", &["reject"]),
    // Transformed data that may not start on a byte boundary (undefined
    // 30): refused, the only reading so far.
    issue("transform-start", &["reject"]),
    // An OnContainerUpdateTrigger naming a container that others derive
    // from (ambiguous 105): refused where a packet of a derived container
    // would trigger it; triggered by every container derived from it, as
    // tcs-xtce 0 read it; or only by that container itself.
    was(
        "trigger-abstract-container",
        &["reject", "derived-too", "exact"],
        &["derived-too"],
    ),
    // An algorithm's triggerContainer (ambiguous 106): refused, the only
    // reading, where a packet triggers the algorithm.
    issue("trigger-container", &["reject"]),
    // A CustomAlgorithm without a TriggerSet (undefined 127): refused
    // where a packet holds one of its inputs; never run by a packet, as
    // tcs-xtce 0 read it; or run on an update of any of its inputs.
    was(
        "trigger-none",
        &["reject", "never", "any-input"],
        &["never"],
    ),
    // What an OnParameterUpdateTrigger counts as an update (ambiguous
    // 104): refused where a packet triggers an algorithm only by one;
    // every sample, as tcs-xtce 0 read it; or only a value that differs
    // from the last, which needs a processor and isn't implemented.
    was(
        "trigger-update",
        &["reject", "every-sample", "changed-value"],
        &["every-sample"],
    ),
    // An operation of a MathOperation that XTCE leaves undefined, such as
    // / by 0 (undefined 47): the value it gives fails at run time, or it
    // gives its floating-point result, an infinity or NaN, as tcs-xtce 0
    // gave it. No reject: nearly every operator is undefined for some
    // operand, and only a value a packet holds relies on the point.
    was(
        "undefined-arithmetic",
        &["runtime-error", "float-result"],
        &["float-result"],
    ),
    // Under dynamic-match:overlay, a matched derived container that gives
    // its own BinaryEncoding/SizeInBits, which 660.1-G-2 5.5 leaves out of
    // the overlay's extent, given by the largest EntryList (incomplete 41;
    // the user, 2026-12-22, Q214 D4, and 2026-12-30): refused, or each
    // match's extent its own size where it gives one, from the included
    // container's start, the overlay ending at the furthest.
    issue("union-size", &["reject", "declared-size"]),
    // A Unit whose text has XML white space at either end, which XTCE
    // leaves unsaid whether the unit includes (the user, 2026-12-24,
    // Q396): refused, its text kept as written, or trimmed at both ends.
    issue("unit-text-space", &["reject", "as-written", "trim"]),
    was(
        "unlisted-enum",
        &["reject", "runtime-error", "accept"],
        &["runtime-error"],
    ),
    // The alarm level of an enumeration's raw value that no label lists,
    // which unlisted-enum:accept keeps (undefined 46): refused where the
    // type's encoding can hold one, or the alarm's defaultAlarmLevel, as
    // tcs-xtce 0 read it, or a level of its own, one reading per level
    // above normal, as the schema makes it an alarm case.
    was(
        "unlisted-enum-alarm",
        &[
            "reject",
            "default-level",
            "watch",
            "warning",
            "distress",
            "critical",
            "severe",
        ],
        &["default-level"],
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
    // An XTCE 1.2 CRC with no bitsFromReference, to which 1.2 gives no
    // default (see docs/xtce-version-differences.rst, 1213-022): refused,
    // or read as starting at the reference point itself, 1.3's default
    // of 0.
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
    // text dropped. A matching text is read under both.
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
    // What a false ValidityCondition does (undefined 119): refused on a
    // parameter that feeds an alarm, an algorithm, another parameter's
    // alarm context or ValidityCondition, or a context calibrator's
    // match; the value marked invalid alone; also given no alarm level
    // and not counted by the alarm monitor, as tcs-xtce 0 read it; also
    // absent to algorithms and to the alarm contexts and ValidityConditions
    // of other parameters; or also absent to context calibrators' matches.
    was(
        "validity-effect",
        &[
            "reject",
            "mark-only",
            "no-alarm",
            "withhold",
            "withhold-calibration",
        ],
        &["no-alarm"],
    ),
    // A ValidityCondition on a parameter that no container holds, whose
    // values come only from a command's ParameterToSet, an application's
    // set or its initialValue (undefined 192; the user, 2026-12-25, Q472
    // and Q480): refused; judged at each set; judged at each set and for
    // its initialValue once, at processor start; or never judged, as
    // tcs-xtce 0 read it, judging only what a packet gives. Only reject
    // and never are implemented: the other two are a processor's.
    was(
        "validity-without-packet",
        &["reject", "on-set", "on-set-and-initial", "never"],
        &["never"],
    ),
    // An AutoInvert in a VariableFrameStream's SyncStrategy (undefined
    // 186; the user, Q-349-1): XTCE counts badFramesToAutoInvert in
    // frames while searching for a sync marker, and a variable stream has
    // no frame length, no sync marker and no Verify state, and no reading
    // has yet been found reasonable, so refused, the only resolution.
    // tcs-xtce 0 ignored it, which no reading gives, so tcsxtce-0 refuses
    // too.
    issue("variable-stream-auto-invert", &["reject"]),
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
    // Whether a command has a verifier whose ArgumentRestrictionList
    // leaves out the argument values it is sent with (undefined 156; the
    // user, 2026-12-24, Q418 and Q422), where that decides whether it has
    // a FailedVerifier, for set-on-failed and set-on-failed-unverified, or
    // a verifier of a stage an Interlock or alarm suspension waits for, or
    // a parameter to set is made at (the user, 2026-12-30, Q-asv-1), for
    // stage-without-verifier: refused, or the verifier counted as
    // present whatever its list, as tcs-xtce did before. A third reading,
    // per-values, counting it as absent for the values its list leaves
    // out, waits for a way to report a result that depends on the
    // argument values.
    issue("verifier-restricted", &["reject", "present-always"]),
    // A calibrated integer type of more than 64 bits (undefined 22):
    // refused, or calibrated in doubles and rounded to the type.
    issue("wide-calibration", &["reject", "double"]),
    // A condition that reads, from the current value table, a parameter
    // whose ValidityCondition withholds its value under --resolve-open
    // validity-effect:withhold or withhold-calibration (undefined 119;
    // docs/cvt-design.rst, O3): refused; read as no value, which the
    // condition's no-value-yet- point decides; or the latest value that
    // was valid.
    issue(
        "withheld-across-packets",
        &["reject", "no-value", "last-valid"],
    ),
    // What an algorithm does with an input withheld under
    // --resolve-open validity-effect:withhold or withhold-calibration
    // (undefined 119): refused where one may be; run without it, as when
    // a packet doesn't hold it; or not run.
    issue("withheld-input", &["reject", "absent", "skip"]),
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
    /// The statement it departs from; for a departure that is also an
    /// issue XTCE leaves open (one of [`ISSUES`]), what XTCE leaves open.
    pub statement: &'static str,
}

/// Each departure `--match-implementation` can copy, in the order the
/// manual lists them.
pub const DEPARTURES: [Departure; 19] = [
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
    Departure {
        tag: "alarm-bounds",
        implementations: &[("yamcs", "bound-normal")],
        statement: "an alarm range of the outside form puts an inclusive \
                    bound in alarm and an exclusive one in the normal \
                    range, as the Element Description's example has it",
    },
    Departure {
        tag: "unit-inheritance",
        implementations: &[("yamcs", "never")],
        statement: "a type with a baseType and no UnitSet of its own has \
                    its base type's, as every --resolve-open \
                    base-type-merge reading has it",
    },
    // The Green Book reads an IncludeCondition's reference that no entry
    // of the packet answers as the parameter's last recorded value
    // (undefined 168); Yamcs finds it undefined, includes the entry only
    // where the condition holds, and so leaves it out.
    Departure {
        tag: "include-condition-outside-packet",
        implementations: &[("yamcs", "skip-entry")],
        statement: "an IncludeCondition's reference that no entry of the \
                    packet answers is the parameter's last recorded value, \
                    as the Green Book's 3.4.4, 5.8.3 and 5.8.4 say",
    },
    // Yamcs takes a ground parameter for a telemetered one (undefined
    // 170): its DataSource.java treats GROUND as TELEMETERED.
    Departure {
        tag: "packet-data-source",
        implementations: &[("yamcs", "ground-telemetered")],
        statement: "XTCE doesn't say what a container entry that places a \
                    parameter whose dataSource is derived, local or \
                    ground means (undefined 170)",
    },
    // Yamcs never reads an ArgumentRefEntry's IncludeCondition (undefined
    // 171): its XtceStaxReader skips it, so the entry is always there.
    Departure {
        tag: "condition-unplaced-argument",
        implementations: &[("yamcs", "include-entry")],
        statement: "XTCE doesn't say what a command entry's \
                    IncludeCondition on an argument no entry places \
                    compares (undefined 171)",
    },
    // Yamcs keeps a constant parameter's initial value as its current
    // value whatever a packet holds (undefined 176): its LastValueCache
    // gives a constant's initial value always.
    Departure {
        tag: "constant-changed",
        implementations: &[("yamcs", "keep-first")],
        statement: "XTCE doesn't say what a packet that holds a value of a \
                    constant parameter other than its current value means \
                    (undefined 176)",
    },
    // Yamcs matches an ArgumentAssignment to an argument by its whole name
    // only (undefined 173): its MetaCommandProcessor takes the whole
    // argument's value, and an assignment to an element or member of it
    // names no argument, and does nothing.
    Departure {
        tag: "assignment-whole-and-part",
        implementations: &[("yamcs", "whole-only")],
        statement: "XTCE doesn't say what an ArgumentAssignmentList that \
                    assigns an argument whole and a part of it gives the \
                    part (undefined 173)",
    },
    Departure {
        tag: "polynomial-terms",
        implementations: &[("yamcs", "override")],
        statement: "nothing: what two terms of one exponent in a \
                    polynomial mean is left open (contradictory 86), and \
                    this copies the reading Yamcs takes",
    },
    Departure {
        tag: "spline-point-order",
        implementations: &[("yamcs", "step-above")],
        statement: "XTCE doesn't say which of two spline points at one \
                    raw value applies there (undefined 118)",
    },
];

/// The issues whose resolution does what a departure's implementation
/// does, so that `--resolve-open` and `--match-implementation` may both
/// give them: each the tag, the resolution and the implementation.
const AGREEING: [(&str, &str, &str); 3] = [
    ("aggregate-array", "allow", "yamcs"),
    ("polynomial-terms", "override", "yamcs"),
    ("spline-point-order", "step-above", "yamcs"),
];

/// Splits a flag's value into its comma-separated items, refusing an empty
/// value, an empty item (two commas in a row, a comma first or last) and
/// any white space but the one space that may follow a comma.
/// `--resolve-open`, `--match-implementation` and `--allow-behaviour` share
/// it, so that all three refuse alike, wherever their values are read: the
/// command line, the bridges and the editor.
///
/// Items are separated by a comma, or by a comma and exactly one space
/// (`a,b` and `a, b` are the same two items). A space before a comma, two
/// spaces, a tab or new line, white space first or last in the value, and
/// a space inside an item are refused.
///
/// # Arguments
///
/// * `flag` - The flag, such as `--resolve-open`, for the message.
/// * `form` - What an item looks like, such as `issue:resolution`, for the
///            message.
/// * `text` - The flag's value.
///
/// # Returns
///
/// The items, as written, in order.
///
/// # Errors
///
/// Invalid, naming the flag, which item is wrong and the column in the
/// value, and how to write it.
pub(crate) fn split_items<'t>(
    flag: &str,
    form: &str,
    text: &'t str,
) -> Result<Vec<&'t str>, Error> {
    if text.trim().is_empty() {
        return Err(Error::Invalid(
            format!(
                "\x02{flag}: a value is empty ('{text}'): give one or more \
                 {form} items separated by single commas"
            )
            .into(),
        ));
    }
    let mut items = Vec::new();
    let mut start = 0;
    let pieces: Vec<&str> = text.split(',').collect();
    for (n, raw) in pieces.iter().enumerate() {
        let lead = usize::from(n > 0 && raw.starts_with(' '));
        let body = &raw[lead..];
        let at = start + lead;
        start += raw.len() + 1;
        let wrong = |column_at: usize, what: &str, fix: &str| {
            let column = text[..column_at].chars().count() + 1;
            Error::Invalid(
                format!(
                    "\x02{flag}: '{text}': item {}, column {column}: \
                     {what}: {fix}",
                    n + 1
                )
                .into(),
            )
        };
        if body.is_empty() {
            let column = text[..at].chars().count() + 1;
            return Err(Error::Invalid(
                format!(
                    "\x02{flag}: '{text}': item {} is empty (column \
                     {column}): give {form} items separated by single \
                     commas, with no comma before the first or after the \
                     last",
                    n + 1
                )
                .into(),
            ));
        }
        let Some((p, c)) = body.char_indices().find(|(_, c)| c.is_whitespace())
        else {
            items.push(body);
            continue;
        };
        let name = match c {
            ' ' => "a space".to_string(),
            '\t' => "a tab".to_string(),
            '\n' | '\r' => "a new line".to_string(),
            c => format!("the white space character U+{:04X}", c as u32),
        };
        let after = &body[p + c.len_utf8()..];
        let (what, fix) = if p == 0 {
            (
                format!("{name} starts the item"),
                "separate items with a comma alone, or a comma and one \
                 space, and leave no other white space",
            )
        } else if after.trim().is_empty() && n + 1 < pieces.len() {
            (
                format!("{name} comes before the comma"),
                "remove it: a comma follows its item directly",
            )
        } else if after.trim().is_empty() {
            (
                format!("{name} ends the value"),
                "remove the white space after the last item",
            )
        } else {
            (
                format!("{name} is inside the item"),
                "remove it: an item has no white space in it",
            )
        };
        return Err(wrong(at + p, &what, fix));
    }
    Ok(items)
}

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
    Error::Invalid(format!("\x02--match-implementation: {text}").into())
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
    Error::Invalid(format!("\x02--resolve-open: {text}").into())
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
    worded(tag, where_, what, false, &[])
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
    let is = &ISSUES[Resolutions::index(tag)];
    let others: Vec<&str> = is
        .resolutions
        .iter()
        .copied()
        .filter(|r| *r != "reject")
        .collect();
    worded(tag, where_, what, pinned, &others)
}

/// Words the refusal of an issue's `reject` resolution, as
/// [`rejection_as`] does, offering the resolutions that read the
/// construct.
///
/// # Arguments
///
/// * `tag`    - The issue's tag, one of [`ISSUES`].
/// * `where_` - What has the construct, for the message.
/// * `what`   - The construct, and why the readings differ on it.
/// * `pinned` - Whether the issue's pin refuses it, rather than `reject`.
/// * `others` - The resolutions other than `reject` that read the
///              construct, and so are offered: all of them, or some, each
///              then named as `tag:resolution`; with none, it is said to
///              have no reading.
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
    others: &[&str],
) -> String {
    let is = &ISSUES[Resolutions::index(tag)];
    let all = is.resolutions.len() == others.len() + 1;
    let mut instead = match others.len() {
        0 => String::new(),
        1 if all => {
            format!(", or give {tag} its other resolution, {}", others[0])
        }
        _ if all => format!(
            ", or give {tag} one of its other resolutions, {}",
            others.join(", ")
        ),
        _ => {
            let named: Vec<String> = others
                .iter()
                .map(|r| format!("\x01--resolve-open {tag}:{r}"))
                .collect();
            format!(", or give {}", named.join(" or "))
        }
    };
    // The pin is offered only where the reading it gives reads the
    // construct.
    let old = is
        .versions
        .first()
        .filter(|v| **v != "reject" && !pinned && (all || others.contains(*v)));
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
         \x02--resolve-open {tag}:{by}: change the document{instead}"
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

/// Refuses a construct as unsupported, as [`rejected`] does, where only
/// some of the issue's other resolutions read it: those are offered, each
/// named as `tag:resolution`, and the rest, which read other constructs,
/// aren't.
///
/// # Arguments
///
/// * `tag`     - The issue's tag, one of [`ISSUES`].
/// * `where_`  - What has the construct, for the message.
/// * `what`    - The construct, and why the readings differ on it.
/// * `offered` - The resolutions that read it.
///
/// # Returns
///
/// Never.
///
/// # Errors
///
/// Always Unsupported, naming the issue and the resolutions offered.
///
/// # Panics
///
/// If the issue is unknown.
pub fn rejected_offering<T>(
    tag: &str,
    where_: &str,
    what: &str,
    offered: &[&str],
) -> Result<T, Error> {
    crate::model::unsupported(worded(tag, where_, what, false, offered))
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
/// The rounding: `all`, or else half up through a calibrator, as Yamcs's
/// `NumericCalibratorProc` does, and towards zero without one, as its
/// `ArgumentTypeProcessor` does. A value that rounds below 0 is out of
/// range for an unsigned integer under each.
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
    /// The directory OMG's XTCE schemas are looked for in first, as
    /// `--schema-dir` gives it; `None` to look only in the user's data
    /// directory and a checkout's `references/`. It changes nothing a
    /// document means, only where the schema it is checked against is
    /// found.
    schema_dir: Option<std::path::PathBuf>,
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
            schema_dir: None,
        }
    }
}

impl Resolutions {
    /// Sets the directory OMG's XTCE schemas are looked for in first,
    /// before the user's data directory and a checkout's `references/`:
    /// what `--schema-dir` gives. Each version's schema is looked for
    /// there as `xtce-<version>.xsd`, such as `xtce-1.3.xsd`.
    ///
    /// # Arguments
    ///
    /// * `dir` - The directory, or `None` to look only in the others.
    pub fn set_schema_dir(&mut self, dir: Option<std::path::PathBuf>) {
        self.schema_dir = dir;
    }

    /// Gives the directory OMG's XTCE schemas are looked for in first.
    ///
    /// # Returns
    ///
    /// The directory, as [`Resolutions::set_schema_dir`] set it, or
    /// `None`.
    pub fn schema_dir(&self) -> Option<&std::path::Path> {
        self.schema_dir.as_deref()
    }

    /// Parses `--resolve-open` values: each a comma-separated list of
    /// `issue:resolution`, `issue:tcsxtce-<major>` or
    /// `all:tcsxtce-<major>`. The values accumulate, read in the order
    /// given, and a later one for the same issue wins, within one value or
    /// across values. An empty value, or an empty item (two commas in a
    /// row, or a comma first or last), is refused.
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
    /// Invalid, if a value or an item is empty, an item isn't one of
    /// those forms, names an unknown
    /// issue or resolution, or a version that is
    /// newer than this tcs-xtce, has a minor number, or predates the
    /// issue.
    pub fn parse<'s, I>(texts: I) -> Result<Self, Error>
    where
        I: IntoIterator<Item = &'s str>,
    {
        let mut out = Resolutions::default();
        for text in texts {
            for item in split_items("--resolve-open", "issue:resolution", text)?
            {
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
                     XTCE leaves open: give it to \x01--match-implementation",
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
        let not_yet = not_built(issue, resolution);
        if let Some(why) =
            not_yet.or_else(|| not_implemented(issue, resolution))
        {
            let others = implemented_others(issue);
            let instead = match others.len() {
                0 => "reject, the default".to_string(),
                _ => format!("reject or {}", others.join(", ")),
            };
            if not_yet.is_some() {
                return Err(invalid(format!(
                    "'{item}' is not implemented yet: {why}; give {issue} \
                     {instead}"
                )));
            }
            return Err(invalid(format!(
                "'{item}' is not implemented: {why}, which is the work of \
                 a processor of the data, not of tcs-xtce; give {issue} \
                 {instead}"
            )));
        }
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
    /// Invalid, if the value or an item is empty, an item isn't
    /// `departure:implementation`, names an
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
            for item in split_items(
                "--match-implementation",
                "departure:implementation",
                text,
            )? {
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
                 \x02--resolve-open resolves"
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
                    "{tag} is given to \x02--resolve-open too: give it to one \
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

    /// Leaves out the `--resolve-open` values left empty, each standing for
    /// none, as `--resolve-open` refuses an empty value.
    ///
    /// # Arguments
    ///
    /// * `values` - The values.
    ///
    /// # Returns
    ///
    /// Those that aren't empty, in order.
    fn given<const N: usize>(values: [&str; N]) -> impl Iterator<Item = &str> {
        values.into_iter().filter(|v| !v.is_empty())
    }

    /// Parses a value expected to be refused, and gives the message.
    ///
    /// # Arguments
    ///
    /// * `bad` - The `--resolve-open` value.
    ///
    /// # Returns
    ///
    /// The error's text, naming settings as the command line's options.
    fn refused(bad: &str) -> String {
        match Resolutions::parse([bad]) {
            Err(Error::Invalid(m)) => {
                m.render(crate::setting::Spelling::CommandLine)
            }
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
    fn empty_values_and_items_are_refused() {
        for (bad, says) in [
            ("overlap:runtime-error,,path-scope:exact", "item 2 is empty"),
            (",overlap:runtime-error", "item 1 is empty"),
            ("overlap:runtime-error,", "item 2 is empty"),
            (
                "overlap:runtime-error, ,path-scope:exact",
                "item 2 is empty",
            ),
            ("", "a value is empty"),
            ("  ", "a value is empty"),
        ] {
            let m = refused(bad);
            assert!(m.contains(says), "{bad}: {m}");
            assert!(m.contains("--resolve-open"), "{bad}: {m}");
            assert!(m.contains("separated by single commas"), "{bad}: {m}");
        }
        // An empty value among good ones is refused too.
        assert!(Resolutions::parse(["overlap:runtime-error", ""]).is_err());
    }

    #[test]
    fn empty_match_implementation_values_and_items_are_refused() {
        for (bad, says) in [
            (
                "aggregate-array:yamcs,,json-initial:yamcs",
                "item 2 is empty",
            ),
            (",aggregate-array:yamcs", "item 1 is empty"),
            ("aggregate-array:yamcs,", "item 2 is empty"),
            (
                "aggregate-array:yamcs, ,json-initial:yamcs",
                "item 2 is empty",
            ),
            ("", "a value is empty"),
            ("  ", "a value is empty"),
        ] {
            let Err(Error::Invalid(m)) =
                Resolutions::default().match_implementations([bad])
            else {
                panic!("{bad} was not refused");
            };
            let m = m.render(crate::setting::Spelling::CommandLine);
            assert!(m.contains(says), "{bad}: {m}");
            assert!(m.contains("--match-implementation"), "{bad}: {m}");
            assert!(m.contains("separated by single commas"), "{bad}: {m}");
        }
        // An empty value among good ones is refused too, and no value at
        // all is fine.
        assert!(Resolutions::default()
            .match_implementations(["aggregate-array:yamcs", ""])
            .is_err());
        assert!(Resolutions::default()
            .match_implementations(std::iter::empty())
            .is_ok());
    }

    #[test]
    fn the_last_value_for_an_issue_wins_across_values() {
        let r = Resolutions::parse([
            "overlap:runtime-error,path-scope:upward",
            "path-scope:exact",
            "overlap:reject",
        ])
        .unwrap();
        assert!(r.is("overlap", "reject"));
        assert!(r.is("path-scope", "exact"));
        // A later pin wins over an earlier reading, and the reverse.
        let r =
            Resolutions::parse(["all:tcsxtce-0", "path-scope:upward"]).unwrap();
        assert!(r.is("path-scope", "upward"));
        let r =
            Resolutions::parse(["path-scope:upward", "all:tcsxtce-0"]).unwrap();
        assert!(r.is("path-scope", "exact"));
    }

    #[test]
    fn resolutions_not_implemented_are_refused() {
        for (tag, res, _) in NOT_IMPLEMENTED {
            let is = &ISSUES[Resolutions::index(tag)];
            let each: Vec<&str> = if *res == "*" {
                is.resolutions[1..].to_vec()
            } else {
                assert!(is.resolutions.contains(res), "{tag}:{res}");
                vec![res]
            };
            for r in each {
                let m = refused(&format!("{tag}:{r}"));
                assert!(m.contains("is not implemented"), "{m}");
                assert!(m.contains(&format!("give {tag} reject")), "{m}");
            }
            // Its reject, and its pins, are taken.
            Resolutions::parse([format!("{tag}:reject").as_str()]).unwrap();
            Resolutions::parse([format!("{tag}:tcsxtce-0").as_str()]).unwrap();
        }
        let m = refused("trigger-update:changed-value");
        assert!(m.contains("give trigger-update reject or every-sample"));
        let m = refused("no-value-yet-input:wait");
        assert!(m.contains("give no-value-yet-input reject, the default"));
        assert_eq!(
            implemented_others("alarm-reevaluation"),
            ["own-update", "same-packet"]
        );
        // A pin never gives a resolution that isn't implemented.
        for is in ISSUES {
            for v in is.versions {
                assert_eq!(not_implemented(is.tag, v), None, "{}", is.tag);
            }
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
            // The default of each of REJECT_NOT_DEFAULT, as the user
            // approved it.
            let first = match is.tag {
                "path-scope" => "upward",
                "signed-encoding" => "keep-raw",
                t => {
                    assert!(!REJECT_NOT_DEFAULT.contains(&t), "{t}");
                    "reject"
                }
            };
            assert_eq!(is.resolutions[0], first, "{}", is.tag);
            assert!(!is.versions.is_empty(), "{}", is.tag);
            assert!(is.since <= running_major());
            for v in is.versions {
                assert!(is.resolutions.contains(v), "{}", is.tag);
            }
        }
    }

    /// Reads the manual's table of `--resolve-open` issues: each issue's
    /// tag, with its resolutions in the order the table gives them. The
    /// table's rows are one file per issue, docs/issues/resolve-open/
    /// <tag>.rst, which the manual includes in the order of their names.
    ///
    /// # Returns
    ///
    /// The issues, in the table's order.
    ///
    /// # Panics
    ///
    /// If the rows' directory or one of its files can't be read.
    fn manual_table() -> Vec<(String, Vec<String>)> {
        let dir = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/issues/resolve-open"
        );
        let mut files: Vec<_> = std::fs::read_dir(dir)
            .expect("the table's rows")
            .map(|e| e.expect("a row's file").path())
            .filter(|p| p.extension().is_some_and(|x| x == "rst"))
            .collect();
        // In the order of their tags, as the manual has them: by the
        // whole file name, "a-b.rst" would come before "a.rst".
        files.sort_by(|a, b| a.file_stem().cmp(&b.file_stem()));
        let text: String = files
            .iter()
            .map(|p| std::fs::read_to_string(p).expect("a row's file"))
            .collect();
        let mut out: Vec<(String, Vec<String>)> = Vec::new();
        let mut row_start = false;
        for line in text.lines() {
            if let Some(rest) = line.strip_prefix("* -") {
                row_start = true;
                let tag = rest.trim().trim_matches('`');
                if !tag.is_empty() && tag != "Issue" {
                    out.push((tag.to_string(), Vec::new()));
                }
            } else if row_start {
                row_start = false;
                if let (Some(rest), Some(last)) =
                    (line.strip_prefix("  - "), out.last_mut())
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

    /// Readings the manual names as not implemented yet: each
    /// `tag:reading`, which its "Not implemented" list describes.
    const PLANNED: [&str; 8] = [
        "alarm-context-count:count-per-context",
        "check-span:zero-field",
        "forward-condition:history",
        "idle-pattern:fill-gaps",
        "inherited-size:own-packet",
        "instance-past:history",
        "set-on-failed:any-failure",
        "verifier-restricted:per-values",
    ];

    /// Says whether `tag:reading`, as a document names it, is one that
    /// `--resolve-open` or `--match-implementation` takes, or one the
    /// manual names as planned. A tag neither table has, such as `xs` in
    /// `xs:double`, isn't a flag's, and passes.
    ///
    /// # Arguments
    ///
    /// * `tag`     - The text before the colon.
    /// * `reading` - The text after it.
    ///
    /// # Returns
    ///
    /// Whether the pair names something that exists.
    fn named_reading_exists(tag: &str, reading: &str) -> bool {
        let pin = reading
            .strip_prefix("tcsxtce-")
            .is_some_and(|v| v.parse::<u32>().is_ok() || v == "<major>");
        if tag == "all" {
            return pin;
        }
        let issue = ISSUES.iter().find(|i| i.tag == tag);
        let departure = DEPARTURES.iter().find(|d| d.tag == tag);
        if issue.is_none() && departure.is_none() {
            return true;
        }
        pin || issue.is_some_and(|i| i.resolutions.contains(&reading))
            || departure.is_some_and(|d| {
                d.implementations.iter().any(|(n, _)| *n == reading)
            })
            || PLANNED.contains(&format!("{tag}:{reading}").as_str())
    }

    /// Lists the .rst files under a directory, at any depth.
    ///
    /// # Arguments
    ///
    /// * `dir` - The directory.
    /// * `out` - Where the files' paths are added.
    ///
    /// # Panics
    ///
    /// If a directory can't be read.
    fn rst_files(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        for e in std::fs::read_dir(dir).expect("a docs directory") {
            let p = e.expect("a docs entry").path();
            if p.is_dir() {
                rst_files(&p, out);
            } else if p.extension().is_some_and(|x| x == "rst") {
                out.push(p);
            }
        }
    }

    #[test]
    fn readings_the_documents_name_exist() {
        let docs = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/");
        let mut wrong = Vec::new();
        // The two documents, and the issue files they include (made
        // lists among them, which repeat what the files say).
        let mut names: Vec<std::path::PathBuf> =
            ["tcs-xtce.rst", "xtce-issues.rst"]
                .iter()
                .map(|n| std::path::Path::new(docs).join(n))
                .collect();
        rst_files(&std::path::Path::new(docs).join("issues"), &mut names);
        assert!(names.len() > 100, "the issue files weren't found");
        for path in &names {
            let name = path.display();
            let text = std::fs::read_to_string(path).expect("the document");
            // Inline literals are the odd pieces between ``.
            for lit in text.split("``").skip(1).step_by(2) {
                let words = lit
                    .split(|c: char| c.is_whitespace() || c == ',' || c == '=');
                for word in words {
                    let Some((tag, reading)) = word.split_once(':') else {
                        continue;
                    };
                    if !named_reading_exists(tag, reading) {
                        wrong.push(format!("{name}: {word}"));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "no such reading: {wrong:?}");
    }

    #[test]
    fn resolutions_not_built_are_refused() {
        // Undefined 89's pause and reset wait for
        // alarm-context-count:count-per-context.
        for r in ["pause", "reset"] {
            let m = refused(&format!("context-run:{r}"));
            assert!(m.contains("is not implemented yet"), "{m}");
            assert!(m.contains("count-per-context"), "{m}");
            assert!(m.ends_with("give context-run reject, the default"), "{m}");
        }
        // Undefined 157's never-reached and released-at-timeout wait for a
        // report field.
        for r in ["never-reached", "released-at-timeout"] {
            let m = refused(&format!("restricted-stage-empty:{r}"));
            assert!(m.contains("is not implemented yet"), "{m}");
            assert!(m.contains("undefined 157"), "{m}");
            assert!(
                m.ends_with("give restricted-stage-empty reject, the default"),
                "{m}"
            );
        }
        let r = Resolutions::parse(["restricted-stage-empty:reject"]).unwrap();
        assert!(r.is("restricted-stage-empty", "reject"));
        let r = Resolutions::parse(["context-run:reject"]).unwrap();
        assert!(r.is("context-run", "reject"));
        for (tag, name, _) in NOT_BUILT {
            let is = &ISSUES[Resolutions::index(tag)];
            assert!(
                *name == "*" || is.resolutions.contains(name),
                "{tag}:{name}"
            );
            for v in is.versions {
                assert_eq!(not_built(tag, v), None, "{tag}:{v}");
            }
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
    const OLD_DEFAULTS: &[(&str, &str)] = &[
        ("absent-compare", "absent-lowest"),
        ("absent-initial", "absent"),
        ("absolute-path", "root-named"),
        ("alarm-context-count", "one-count"),
        ("alarm-disabled", "chosen"),
        ("alarm-kinds", "most-severe"),
        ("alarm-level-change", "immediate"),
        ("alarm-match", "whole"),
        ("alarm-nesting", "most-severe"),
        ("alarm-reevaluation", "same-packet"),
        ("algorithm-loop", "once-per-update"),
        ("algorithm-names", "share"),
        ("algorithm-output", "double"),
        ("algorithm-output-value", "engineering"),
        ("argument-calibrated", "as-telemetry"),
        ("argument-no-value", "zero"),
        ("array-order", "row-major"),
        ("assignment-initial", "assignment-wins"),
        ("assignment-repeated", "last-wins"),
        ("auto-invert-count", "bits-searched"),
        ("auto-invert-lock-loss", "keep"),
        ("base-assignments", "optional"),
        ("base-type-merge", "table-rules"),
        ("bcd-size", "nibbles"),
        ("binary-partial", "right-aligned"),
        ("binary-span", "exact-bits"),
        ("bit-order-scope", "per-byte"),
        ("bitwise-signed", "twos-complement"),
        ("block-packets", "per-step"),
        ("block-step-values", "any-source"),
        ("boolean-strings", "capitalized"),
        ("boolean-value", "boolean"),
        ("boolean-values", "either"),
        ("calendar-units", "mean"),
        ("calibrated-rounding", "half-up"),
        ("calibration-precision", "libm"),
        ("calibrator-inverse", "invert"),
        ("calibrator-this", "raw"),
        ("change-inside-order", "outside-only"),
        ("change-rate-span", "samples"),
        ("change-sample-span", "total"),
        ("change-sign", "signed"),
        ("change-too-few", "normal"),
        ("charset-byte-order", "charset-wins"),
        ("check-encode", "compute"),
        ("check-location", "ignore"),
        ("check-order", "field-order"),
        ("check-size", "low-bits"),
        ("check-span", "to-field"),
        ("checksum-fletcher", "b-first"),
        ("checksum-sum", "octets"),
        ("checksum-unix-sum", "bsd"),
        ("command-alarm-check", "decode-only"),
        ("command-calibrator", "invert"),
        ("command-container-base", "no-extend"),
        ("command-criteria", "checked"),
        ("complement", "bitwise"),
        ("constant-changed", "update"),
        ("constant-no-initial", "unchecked"),
        ("constraint-sense", "send-when-true"),
        ("context-alarms", "first-active"),
        ("context-no-match", "raw"),
        ("context-none-active", "normal"),
        ("crc-direction", "cancel"),
        ("crc-init", "direct-register"),
        ("custom-alarm-level", "hook-level"),
        ("data-reflect", "reflect-bits"),
        ("derived-check-span", "whole-packet"),
        ("derived-encoding", "keep-base"),
        ("derived-match", "first"),
        ("derived-transform-span", "own-entries"),
        ("double-overflow", "infinity"),
        ("enum-number", "label-first"),
        ("fixed-value-check", "ignore"),
        ("fixed-value-short", "zero-extend"),
        ("flag-pattern", "hdlc"),
        ("float-compare", "double"),
        ("float-overflow", "ieee-overflow"),
        ("float-type-size", "encoding-size"),
        ("idle-pattern", "whole-container"),
        ("included-assignment", "checked"),
        ("instance-past", "from-latest"),
        ("instance-zero", "last"),
        ("integer-prefix", "prefixed"),
        ("json-initial", "strict"),
        ("left-out-read", "absent"),
        ("message-container", "with-base"),
        ("message-match-layout", "each-candidate"),
        ("meta-command-ref", "alias"),
        ("min-conformance", "one"),
        ("missing-terminator", "fill-allocation"),
        ("mixed-bit-order", "share-octet"),
        ("modulo-sign", "floored"),
        ("multi-range-inside", "unspecified-inside"),
        ("multi-range-outside", "watch"),
        ("name-characters", "permissive"),
        ("name-scope", "upward"),
        ("next-container", "direct-only"),
        ("non-abstract-base", "derived"),
        ("nul-width", "whole-character"),
        ("overlap", "overwrite"),
        ("packet-data-source", "decode-as-telemetered"),
        ("parameter-set-ref", "ignore"),
        ("path-scope", "exact"),
        ("path-short-name", "any-name"),
        ("percent-change-baseline-negative", "absolute"),
        ("percent-change-baseline-zero", "error"),
        ("polynomial-terms", "accumulate"),
        ("progress-stage", "as-given"),
        ("range-form", "outside"),
        ("remainder-reflect", "bit-reflect"),
        ("repeat-back-location", "last-copy"),
        ("repeat-count", "count-all"),
        ("repeat-encode", "each-copy"),
        ("restriction-encode", "fill-missing"),
        ("segment-order", "msb-first"),
        ("segment-repeat-order", "count-up"),
        ("sending-inheritance", "inherit"),
        ("signed-encoding", "keep-raw"),
        ("size-overrun", "runtime-error"),
        ("size-tag-byte-order", "most-significant-first"),
        ("size-tag-unit", "bytes"),
        ("spline-extrapolate", "end-segment"),
        ("spline-order", "per-segment"),
        ("spline-point-order", "sort"),
        ("stage-without-verifier", "assumed"),
        ("start-level", "after-inversion"),
        ("start-level-value", "zero"),
        ("starting-index", "offset"),
        ("string-bit-order", "per-byte"),
        ("string-fixed-padding", "keep-padding"),
        ("string-size-includes", "counted-in"),
        ("string-sizes", "tag-or-terminator"),
        ("sync-check", "consecutive"),
        ("sync-pattern-length", "truncate-left"),
        ("trailing-data", "ignore-trailing"),
        ("transform-check", "before"),
        ("trigger-abstract-container", "derived-too"),
        ("trigger-none", "never"),
        ("trigger-update", "every-sample"),
        ("undefined-arithmetic", "float-result"),
        ("unlisted-enum", "runtime-error"),
        ("unlisted-enum-alarm", "default-level"),
        ("unused-bits", "unchecked"),
        ("utf-byte-order", "follow-byte-order"),
        ("valid-range", "runtime-error"),
        ("valid-range-domain", "calibrated"),
        ("valid-range-inheritance", "override"),
        ("validity-effect", "no-alarm"),
        ("validity-without-packet", "never"),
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
        // 1.0 made reject the default of every issue that has one but
        // those of REJECT_NOT_DEFAULT, so tcsxtce-1 gives it, not major
        // version 0's other default; an issue without reject, or one of
        // REJECT_NOT_DEFAULT, keeps its first resolution.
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
    /// The error's text, naming settings as the command line's options.
    fn unmatched(resolve: &str, bad: &str) -> String {
        let mut r = Resolutions::parse(given([resolve])).unwrap();
        match r.match_implementations([bad]) {
            Err(Error::Invalid(m)) => {
                m.render(crate::setting::Spelling::CommandLine)
            }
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
        // The Element Description settles the bounds of an alarm range
        // (ambiguous 13), so Yamcs's reading of them is a departure,
        // and the issue's old readings are no longer taken.
        for old in [
            "alarm-bounds:reject",
            "alarm-bounds:bound-normal",
            "alarm-bounds:tcsxtce-0",
        ] {
            let m = refused(old);
            assert!(m.contains("give it to --match-implementation"), "{m}");
        }
        let mut r = Resolutions::default();
        assert_eq!(r.departs("alarm-bounds"), None);
        r.match_implementations(["alarm-bounds:yamcs"]).unwrap();
        assert_eq!(r.departs("alarm-bounds"), Some("bound-normal"));
        assert_eq!(r.matched(), ["alarm-bounds:yamcs"]);
    }

    #[test]
    fn a_library_caller_is_told_of_the_library_functions() {
        let e = Resolutions::parse(["bit-order:yamcs"]).unwrap_err();
        let m = e.to_string();
        assert!(m.starts_with("Resolutions::parse: "), "{m}");
        assert!(
            m.contains("give it to Resolutions::match_implementations"),
            "{m}"
        );
        let mut r = Resolutions::default();
        let e = r.match_implementations(["nothing:yamcs"]).unwrap_err();
        let m = e.to_string();
        assert!(m.starts_with("Resolutions::match_implementations: "), "{m}");
    }
}
