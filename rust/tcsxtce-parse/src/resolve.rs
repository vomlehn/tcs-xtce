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
pub const NO_REJECT: [&str; 5] = [
    "constant-changed",
    "excluded-value",
    "missing-terminator",
    "trailing-data",
    "undefined-arithmetic",
];

/// The issues that have the resolution `reject` but whose default is
/// another, as the user approved for each: `path-scope` (undefined 91,
/// 2026-12-22) looks for a relative path from each enclosing SpaceSystem
/// in turn, as Yamcs does, although the Element Description reads as
/// `exact`, an exception the user made to following it and to never
/// making another implementation's behaviour the default, with a note
/// asking the XTCE committee to settle the point; `frame-too-long`
/// (undefined 193, 2026-12-31, Q-long-1) cuts a variable frame stream's
/// frame longer than the largest container it holds to that container's
/// size and decodes it, an exception the user made to the rule that the
/// most restrictive reading is the default; its
/// tcsxtce-0 pin gives `reject`, as tcs-xtce 0 dropped such a frame
/// without a word, which no reading does; `array-order` (contradictory
/// 50, 2026-12-31) lays an array out row by row, as the schema says the
/// document means, its other settings serving only data exchanged under
/// an agreement made outside the document; `base-size-pads` (ambiguous 9,
/// the user's decisions Q-dp-26, 2027-01-01, and Q-dp-27, 2027-01-02)
/// doesn't pad a command's part that a base container gives up to the
/// base's SizeInBits, as XTCE's documents settle it, its `padded` offered
/// only so that its tcsxtce-0 pin gives what tcs-xtce 0 did.
pub const REJECT_NOT_DEFAULT: [&str; 4] = [
    "array-order",
    "base-size-pads",
    "frame-too-long",
    "path-scope",
];

/// Rows of [`NOT_IMPLEMENTED`] or [`NOT_BUILT`] by issue: each tag with
/// its rows, each a resolution and why, as build.rs writes them from the
/// issues' files.
type RowsByTag =
    &'static [(&'static str, &'static [(&'static str, &'static str)])];

/// Counts the rows of a list of rows by issue.
///
/// # Arguments
///
/// * `by_tag` - The rows by issue.
///
/// # Returns
///
/// How many rows there are in all.
const fn row_count(by_tag: RowsByTag) -> usize {
    let mut n = 0;
    let mut i = 0;
    while i < by_tag.len() {
        n += by_tag[i].1.len();
        i += 1;
    }
    n
}

/// Makes a list of rows by issue a list of rows, each with its issue's
/// tag first, in the same order: a constant can't be built of slices
/// of unknown length otherwise.
///
/// `N` is how many rows there are, [`row_count`]'s count of them.
///
/// # Arguments
///
/// * `by_tag` - The rows by issue.
///
/// # Returns
///
/// The rows, each the tag, the resolution and why.
///
/// # Panics
///
/// At compile time, where `N` is less than the number of rows. Where it
/// is more, the rows past them are empty, which [`row_count`] never
/// lets happen.
const fn flatten<const N: usize>(
    by_tag: RowsByTag,
) -> [(&'static str, &'static str, &'static str); N] {
    let mut out = [("", "", ""); N];
    let mut k = 0;
    let mut i = 0;
    while i < by_tag.len() {
        let (tag, rows) = by_tag[i];
        let mut j = 0;
        while j < rows.len() {
            out[k] = (tag, rows[j].0, rows[j].1);
            k += 1;
            j += 1;
        }
        i += 1;
    }
    out
}

/// The resolutions the user chose for an issue that tcs-xtce lists but
/// doesn't implement yet, each with the tag, the resolution and why:
/// what they read is the work of a processor, which keeps values from
/// one packet to the next and runs on a clock, not of a codec, which
/// takes each packet alone, or, for `change-seconds-span:per-second`,
/// needs storage that nothing bounds. `--resolve-open` refuses them.
/// Alphabetical by tag; each issue's rows are in its own file,
/// `src/issues/<tag>.not-implemented.rs`.
pub const NOT_IMPLEMENTED: &[(&str, &str, &str)] =
    &flatten::<{ row_count(NOT_IMPLEMENTED_BY_TAG) }>(NOT_IMPLEMENTED_BY_TAG);

/// [`NOT_IMPLEMENTED`]'s rows by tag, from each
/// `src/issues/<tag>.not-implemented.rs`, which build.rs lists.
const NOT_IMPLEMENTED_BY_TAG: RowsByTag =
    include!(concat!(env!("OUT_DIR"), "/not_implemented.rs"));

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
const NOT_BUILT: &[(&str, &str, &str)] =
    &flatten::<{ row_count(NOT_BUILT_BY_TAG) }>(NOT_BUILT_BY_TAG);

/// [`NOT_BUILT`]'s rows by tag, from each `src/issues/<tag>.not-built.rs`,
/// which build.rs lists.
const NOT_BUILT_BY_TAG: RowsByTag =
    include!(concat!(env!("OUT_DIR"), "/not_built.rs"));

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
/// their counts cleanly and wrongly. Each issue is in a file of its own,
/// `src/issues/<tag>.rs`, which build.rs lists in this order, so that
/// branches that each add or change one never edit the same line;
/// `src/issues/README` says what each file holds.
pub const ISSUES: &[Issue] = include!(concat!(env!("OUT_DIR"), "/issues.rs"));

/// The prefix of a resolution that pins an issue to a tcs-xtce version.
const PIN: &str = "tcsxtce-";

/// Resolutions an issue once had, or the manual once named as planned,
/// that it no longer takes, as `(tag, resolution, what replaces it)`: a
/// `--resolve-open` that gives one is refused, naming what to give
/// instead, as well as the resolutions the issue has.
const RETIRED: &[(&str, &str, &str)] = &[
    (
        "inherited-size",
        "own-packet",
        "a concrete container's SizeInBits now sizes its own packet, and \
         inherited-size:not-inherited keeps it from the packets of the \
         containers derived from it (the user's decision Q-dp-6, \
         2027-01-01)",
    ),
    (
        "inherited-size",
        "shared",
        "a concrete container's SizeInBits now sizes its own packet under \
         every resolution, and inherited-size:whole-packet reads what \
         shared read of the packets of the containers derived from it: \
         the size counts all of such a packet, its bases' entries too \
         (the user's decisions Q-dp-4, 2026-12-31, and Q-dp-6, \
         2027-01-01)",
    ),
];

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
pub const DEPARTURES: &[Departure] = &[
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
        implementations: &[
            ("yamcs", "c-bit-field"),
            ("spp", "padded-bytes-reversed"),
        ],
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
    // Yamcs extends a meta-command's base's container whether or not its
    // CommandContainer names it as its BaseContainer (contradictory 25):
    // its MetaCommandContainerProcessor.encode encodes the BaseMetaCommand
    // first whenever there is one.
    Departure {
        tag: "command-container-base",
        implementations: &[("yamcs", "extend")],
        statement: "a CommandContainer is inherited only if its \
                    BaseContainer is set, as the Element Description says, \
                    and its schema element is optional",
    },
    Departure {
        tag: "unit-inheritance",
        implementations: &[("yamcs", "never")],
        statement: "a type with a baseType and no UnitSet of its own has \
                    its base type's, as the Element Description's Table \
                    4-1 has it",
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
    // Yamcs 5.14.2 reads binary data whose SizeInBits is negative
    // (undefined 52): encoding writes all the value's bytes
    // (DataEncodingEncoder.encodeRawBinary); decoding hands a decoding
    // algorithm the rest of the packet (DataEncodingDecoder.extractRaw),
    // and otherwise reads SizeInBits / 8, rounded toward zero, bytes, none
    // for -1 to -7 and an exception below
    // (DataEncodingDecoder.extractRawBinary). tcs-xtce copies it for every
    // negative size that fits the 32-bit int Yamcs's
    // XtceStaxReader.readBinaryDataEncoding keeps.
    Departure {
        tag: "negative-size",
        implementations: &[("yamcs", "write-all-read-truncated")],
        statement: "a binary SizeInBits is the number of bits the value \
                    occupies, which can't be negative",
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
        statement: "a command entry's IncludeCondition on an argument no \
                    entry places compares the value the program gives the \
                    argument, as an ArgumentInstanceRef names an argument \
                    of the meta-command (undefined 171)",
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
    // Yamcs refuses a FixedValueEntry whose binaryValue has fewer bits
    // than its sizeInBits (ambiguous 3): its FixedValueEntry constructor
    // throws (Yamcs 5.14.2, yamcs-xtce FixedValueEntry.java, lines
    // 27-31).
    Departure {
        tag: "fixed-value-short",
        implementations: &[("yamcs", "refuse")],
        statement: "a FixedValueEntry whose binaryValue has fewer bits than \
                    its sizeInBits has zeros above them, as the schema puts \
                    the value at its least significant end",
    },
    Departure {
        tag: "polynomial-terms",
        implementations: &[("yamcs", "override")],
        statement: "each Term is a term of the polynomial, so two of one \
                    exponent both count and their coefficients add \
                    (contradictory 86)",
    },
    Departure {
        tag: "spline-point-order",
        implementations: &[("yamcs", "step-above")],
        statement: "XTCE doesn't say which of two spline points at one \
                    raw value applies there (undefined 118)",
    },
    // Yamcs holds a command until each TransmissionConstraint's condition
    // is true (contradictory 64): 5.14.2's
    // CommandQueueManager.TransmissionConstraintChecker.check leaves the
    // command pending while a constraint's criteria don't match.
    Departure {
        tag: "constraint-sense",
        implementations: &[("yamcs", "send-when-true")],
        statement: "a TransmissionConstraint holds the command while its \
                    condition is true (XTCE 1.3, 6.1.3.2.4)",
    },
    // Yamcs evaluates an argument type's calibrator on the engineering
    // value to encode (contradictory 57): 5.14.2's
    // ArgumentTypeProcessor.decalibrate takes the calibrator
    // ProcessorData.getDecalibrator gives, the one decoding uses, and
    // NumericCalibratorProc.decalibrate evaluates it, as the Element
    // Description reads a command's calibrator.
    Departure {
        tag: "command-calibrator",
        implementations: &[("yamcs", "direct")],
        statement: "a calibrator maps the raw value to the engineering \
                    value, an argument type's too, so that encoding \
                    inverts it (XTCE 1.3 schema, line 2815)",
    },
    // Yamcs inherits a type from its baseType with what the type gives
    // replacing its base type's, elements too, but for a data encoding of
    // the same kind, merged part by part, and an empty enumeration list,
    // which inherits the base type's (contradictory 9): 5.14.2's
    // XtceStaxReader.readParameterBaseTypeAttributes and
    // readArgumentBaseTypeAttributes record the base type, and
    // BaseDataType.Builder.setBaseType (lines 136-141) links the type's
    // encoding to the base's. tcs-xtce read it so as --resolve-open
    // base-type-merge:replace-or-merge before the point was settled.
    Departure {
        tag: "base-type-merge",
        implementations: &[("yamcs", "replace-or-merge")],
        statement: "a derived type may redefine its base type's attributes \
                    (XTCE 1.3 schema, line 3241), and its elements are \
                    inherited as the Element Description's Tables 4-1 and \
                    4-2 say",
    },
    // Yamcs reads a calibrator's ThisParameterOperand as the raw value
    // being calibrated (ambiguous 5): 5.14.2's
    // MathOperationCalibratorFactory (yamcs-core, around line 98) pushes
    // the calibrator's input for THIS_PARAMETER_OPERAND, and its
    // XtceStaxReader (yamcs-xtce, around line 1545) refuses a
    // ParameterInstanceRefOperand in a calibrator, so the operand is the
    // only way a Yamcs calibrator reaches its input.
    Departure {
        tag: "calibrator-this",
        implementations: &[("yamcs", "raw")],
        statement: "a calibrator's ThisParameterOperand is \"the \
                    calibrator's value only\", and the raw value needs a \
                    ParameterInstanceRefOperand (XTCE 1.3 schema, line \
                    2866)",
    },
];

/// The issues whose resolution does what a departure's implementation
/// does, so that `--resolve-open` and `--match-implementation` may both
/// give them: each the tag, the resolution and the implementation.
const AGREEING: [(&str, &str, &str); 1] =
    [("spline-point-order", "step-above", "yamcs")];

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

/// Which resolution of an issue refuses a construct, for the wording of
/// the refusal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum By<'a> {
    /// The issue's `reject`, the default.
    Reject,
    /// The issue's `tcsxtce-<major>` pin, where the version it names
    /// refused the construct; the pin is then not offered as what relaxes
    /// it.
    Pin,
    /// Another reading, named, that refuses the construct.
    Reading(&'a str),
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
    worded(tag, where_, what, By::Reject, &[])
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
/// The message, naming the issue, its other resolutions that are built
/// and, where tcs-xtce 0 read it otherwise and `pinned` is false, the pins
/// that take that reading.
///
/// # Panics
///
/// If the issue is unknown.
fn rejection_as(tag: &str, where_: &str, what: &str, pinned: bool) -> String {
    // A resolution not built or implemented would only be refused in its
    // turn, so it isn't offered.
    let by = if pinned { By::Pin } else { By::Reject };
    worded(tag, where_, what, by, &implemented_others(tag))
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
/// * `by`     - The resolution that refuses it.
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
    by: By<'_>,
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
    let old = is.versions.first().filter(|v| {
        **v != "reject" && by != By::Pin && (all || others.contains(*v))
    });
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
    let by = match by {
        By::Reject => "reject rejects it".to_string(),
        By::Pin => format!(
            "{PIN}{} rejects it, as tcs-xtce {} did",
            is.since, is.since
        ),
        By::Reading(r) => format!("{r} rejects it"),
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
    crate::model::unsupported(worded(tag, where_, what, By::Reject, offered))
}

/// Refuses a construct as unsupported under whichever resolution of an
/// issue was chosen, where that resolution doesn't read it: `reject`, as
/// [`rejected_offering`] does; a `tcsxtce-<major>` pin, whose version
/// refused it, as [`rejected_as`] does; or another reading that refuses
/// it, such as `compare-kinds:same-kind` with an integer and a float.
/// The resolutions that read it are offered.
///
/// # Arguments
///
/// * `resolve` - The resolutions chosen.
/// * `tag`     - The issue's tag, one of [`ISSUES`].
/// * `where_`  - What has the construct, for the message.
/// * `what`    - The construct, and why the readings differ on it.
/// * `offered` - The resolutions that read it, each named as
///               `tag:resolution`.
///
/// # Returns
///
/// Never.
///
/// # Errors
///
/// Always Unsupported, naming the issue, the resolution that refuses it
/// and the resolutions offered.
///
/// # Panics
///
/// If the issue is unknown.
pub fn refused_under<T>(
    resolve: &Resolutions,
    tag: &str,
    where_: &str,
    what: &str,
    offered: &[&str],
) -> Result<T, Error> {
    let chosen = resolve.get(tag);
    let by = if chosen == "reject" {
        By::Reject
    } else if resolve.pinned(tag).is_some() {
        By::Pin
    } else {
        By::Reading(chosen)
    };
    crate::model::unsupported(worded(tag, where_, what, by, offered))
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
            if let Some((_, _, why)) = RETIRED
                .iter()
                .find(|(t, r, _)| *t == issue && *r == resolution)
            {
                return Err(invalid(format!(
                    "{issue} no longer has the resolution '{resolution}': \
                     {why}; its resolutions are {}, and {PIN}<major>",
                    is.resolutions.join(", ")
                )));
            }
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
            "overlap:runtime-error, array-order:column-major",
            "array-order:row-major",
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
            ("bit-order:yamcs,,json-initial:yamcs", "item 2 is empty"),
            (",bit-order:yamcs", "item 1 is empty"),
            ("bit-order:yamcs,", "item 2 is empty"),
            ("bit-order:yamcs, ,json-initial:yamcs", "item 2 is empty"),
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
            .match_implementations(["bit-order:yamcs", ""])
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
        let m = refused("alarm-reevaluation:any-named");
        assert!(m.contains("give alarm-reevaluation reject or own-update"));
        let m = refused("no-value-yet-input:wait");
        assert!(m.contains("give no-value-yet-input reject, the default"));
        assert_eq!(implemented_others("alarm-reevaluation"), ["own-update"]);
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
                "array-order" => "row-major",
                "base-size-pads" => "not-padded",
                "frame-too-long" => "truncate",
                "path-scope" => "upward",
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
    fn each_issue_is_in_the_file_named_for_it() {
        // build.rs lists src/issues/<tag>.rs by the names of the files,
        // and the tags of NOT_IMPLEMENTED and NOT_BUILT come from them
        // too, so each file's issue must have the tag its name gives.
        let dir =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/issues");
        let mut named: Vec<String> = std::fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .filter_map(|n| n.strip_suffix(".rs").map(str::to_string))
            .filter(|t| !t.contains('.'))
            .collect();
        named.sort_unstable();
        let tags: Vec<&str> = ISSUES.iter().map(|i| i.tag).collect();
        assert_eq!(named, tags, "a file of src/issues/ has another's tag");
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
    const PLANNED: [&str; 6] = [
        "alarm-context-count:count-per-context",
        "check-span:zero-field",
        "forward-condition:history",
        "idle-pattern:fill-gaps",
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

    /// Reads the issues whose default was another reading before
    /// `reject` became every issue's default, each with that reading,
    /// from `tests/tcsxtce-0/`: a file `<tag>.txt` for each, holding the
    /// line `<tag>:<reading>`, a record kept apart from the issues' own
    /// files (its README says why).
    ///
    /// # Returns
    ///
    /// Each tag with its reading.
    ///
    /// # Panics
    ///
    /// If the directory can't be read, or a file there other than the
    /// README isn't named `<tag>.txt` for an issue of [`ISSUES`] or
    /// doesn't hold that one line.
    fn old_defaults() -> Vec<(String, String)> {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/tcsxtce-0");
        let mut out = Vec::new();
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_str().unwrap();
            if name == "README" {
                continue;
            }
            let tag = name.strip_suffix(".txt").unwrap_or_else(|| {
                panic!("{}: not named <tag>.txt", path.display())
            });
            assert!(
                ISSUES.iter().any(|is| is.tag == tag),
                "{}: {tag} is no issue of ISSUES",
                path.display()
            );
            let text = std::fs::read_to_string(&path).unwrap();
            let reading = text
                .strip_suffix('\n')
                .and_then(|line| line.strip_prefix(tag))
                .and_then(|rest| rest.strip_prefix(':'))
                .filter(|r| !r.is_empty() && !r.contains(['\n', ':', ' ']))
                .unwrap_or_else(|| {
                    panic!(
                        "{}: doesn't hold the one line {tag}:<reading>",
                        path.display()
                    )
                });
            out.push((tag.to_string(), reading.to_string()));
        }
        out
    }

    /// A refusal offers only the resolutions that are built: one not
    /// built or implemented would only be refused when given.
    #[test]
    fn refusals_offer_only_built_resolutions() {
        let mut seen = 0;
        for (tag, r, _) in NOT_BUILT.iter().chain(NOT_IMPLEMENTED) {
            let names: Vec<&str> = if *r == "*" {
                ISSUES[Resolutions::index(tag)]
                    .resolutions
                    .iter()
                    .copied()
                    .filter(|r| *r != "reject")
                    .collect()
            } else {
                vec![*r]
            };
            let text = rejection(tag, "/S/X", "a construct");
            for name in names {
                seen += 1;
                assert!(
                    !text.split([',', ' ']).any(|w| w == name),
                    "{tag}:{name} offered in {text:?}"
                );
            }
        }
        assert!(seen > 0);
    }

    #[test]
    fn version_0_pins_give_the_old_defaults() {
        let all = Resolutions::parse(["all:tcsxtce-0"]).unwrap();
        let none = Resolutions::default();
        let old_defaults = old_defaults();
        for is in ISSUES {
            let first = is.resolutions[0];
            assert_eq!(none.get(is.tag), first, "{}", is.tag);
            let old = old_defaults
                .iter()
                .find(|(t, _)| t == is.tag)
                .map_or(first, |(_, o)| o.as_str());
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
    fn retired_resolutions_are_refused_naming_what_replaces_them() {
        for (tag, reading, _) in RETIRED {
            let issue = ISSUES.iter().find(|i| i.tag == *tag).unwrap();
            assert!(!issue.resolutions.contains(reading), "{tag}:{reading}");
        }
        let Err(e) = Resolutions::parse(["inherited-size:shared"]) else {
            panic!("inherited-size:shared was taken");
        };
        let m = e.to_string();
        assert!(m.contains("no longer has the resolution 'shared'"), "{m}");
        assert!(m.contains("inherited-size:whole-packet reads"), "{m}");
        assert!(m.contains("inherit-literally, not-inherited"), "{m}");
        let Err(e) = Resolutions::parse(["inherited-size:own-packet"]) else {
            panic!("inherited-size:own-packet was taken");
        };
        let m = e.to_string();
        assert!(m.contains("inherited-size:not-inherited keeps"), "{m}");
    }

    #[test]
    fn rejections_name_what_relaxes_them() {
        let m = rejection("overlap", "P", "it overlaps");
        assert!(m.contains("--resolve-open overlap:reject rejects it"));
        assert!(m.contains("overwrite, runtime-error"), "{m}");
        assert!(m.ends_with("overlap:tcsxtce-0 or all:tcsxtce-0"), "{m}");
        assert!(m.contains("tcs-xtce 0 took by default, overwrite"), "{m}");
        let m = rejection("union-size", "P", "it has a size");
        assert!(m.contains("its other resolution, declared-size"), "{m}");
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
        assert_eq!(r.departs("json-initial"), None);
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
                "partial-byte-order:octet-groups",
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
    fn points_the_documents_settle_have_no_option() {
        // XTCE's text settles each of these (see each issue's reading in
        // the manual), so tcs-xtce always takes the settled reading and
        // --resolve-open names none of them.
        for tag in [
            "alias-refs",
            "argument-calibrated",
            "assignment-initial",
            "block-step-abstract",
            "check-encode",
            "context-alarms",
            "context-held-alarm",
            "context-no-match",
            "empty-context-alarm",
            "self-name",
            "set-derivation-12",
            "system-alias-path",
            "trigger-update",
        ] {
            assert!(ISSUES.iter().all(|is| is.tag != tag), "{tag}");
            let m = refused(&format!("{tag}:reject"));
            assert!(m.contains(&format!("no issue '{tag}'")), "{m}");
        }
        // restriction-pattern keeps only the syntax, which nothing
        // settles: whether a pattern matches the whole string the
        // Element Description does (undefined 18).
        assert_eq!(
            ISSUES[Resolutions::index("restriction-pattern")].resolutions,
            ["reject"]
        );
        // Yamcs's reading of undefined 171, which XTCE settles, is a
        // departure that --match-implementation copies.
        for old in [
            "condition-unplaced-argument:reject",
            "condition-unplaced-argument:argument-value",
        ] {
            let m = refused(old);
            assert!(m.contains("give it to --match-implementation"), "{m}");
        }
        let mut r = Resolutions::default();
        r.match_implementations(["condition-unplaced-argument:yamcs"])
            .unwrap();
        assert_eq!(
            r.departs("condition-unplaced-argument"),
            Some("include-entry")
        );
    }

    #[test]
    fn command_container_base_is_a_departure() {
        // A CommandContainer without a BaseContainer is its own entries
        // alone (contradictory 25, settled), so Yamcs's extending its
        // base's container is a departure, and the open point's old
        // readings are no longer taken.
        for old in [
            "command-container-base:reject",
            "command-container-base:extend",
            "command-container-base:yamcs",
        ] {
            let m = refused(old);
            assert!(m.contains("give it to --match-implementation"), "{m}");
        }
        let mut r = Resolutions::default();
        assert_eq!(r.departs("command-container-base"), None);
        r.match_implementations(["command-container-base:yamcs"])
            .unwrap();
        assert_eq!(r.departs("command-container-base"), Some("extend"));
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
