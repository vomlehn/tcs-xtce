//! The resolutions of what XTCE leaves open, which `--resolve-open`
//! chooses: for each issue, a tag, and the ways tcs-xtce can take it, the
//! first the default. See "Where XTCE is undefined, ambiguous or
//! contradictory" in docs/tcs-xtce.rst.
//!
//! Every issue has the resolution `reject`, which rejects a document
//! only where the issue's readings would give it different results, and
//! may be pinned to the resolution a tcs-xtce major version took by
//! default with `tcsxtce-<major>`, or every issue at once with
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
    /// `since` on; the last is the default, the first of `resolutions`.
    pub versions: &'static [&'static str],
    /// Resolution names a published tcs-xtce took that were renamed,
    /// each with its new name.
    pub renamed: &'static [(&'static str, &'static str)],
}

/// Makes an issue that tcs-xtce has had since major version 0, with
/// its default the same in every version since.
///
/// # Arguments
///
/// * `tag`         - The issue's tag.
/// * `resolutions` - Its resolutions, the default first.
/// * `renamed`     - Published resolution names since renamed, each
///                   with its new name.
///
/// # Returns
///
/// The issue.
const fn issue(
    tag: &'static str,
    resolutions: &'static [&'static str],
    renamed: &'static [(&'static str, &'static str)],
) -> Issue {
    Issue {
        tag,
        resolutions,
        since: 0,
        versions: std::slice::from_ref(&resolutions[0]),
        renamed,
    }
}

/// A refusal published as `refuse`, now `reject`.
const REFUSE_REJECT: &[(&str, &str)] = &[("refuse", "reject")];

/// A run-time failure published as `refuse`, now `runtime-error`.
const REFUSE_RUNTIME: &[(&str, &str)] = &[("refuse", "runtime-error")];

/// Each issue, in the order the manual lists them.
pub const ISSUES: [Issue; 97] = [
    issue("little-endian", &["reject", "spp"], &[("xtce", "reject")]),
    issue("byte-order-mark", &["xtce", "big-endian", "reject"], &[]),
    issue(
        "charset-byte-order",
        &["charset", "byte-order", "reject"],
        REFUSE_REJECT,
    ),
    issue("fixed-value-short", &["pad", "reject"], REFUSE_REJECT),
    issue("unused-bits", &["ignore", "check", "reject"], &[]),
    issue(
        "overlap",
        &["overwrite", "runtime-error", "reject"],
        REFUSE_RUNTIME,
    ),
    issue("fixed-string", &["field", "zero", "reject"], &[]),
    issue("base-type", &["green-book", "yamcs", "reject"], &[]),
    issue("alarm-bounds", &["green-book", "yamcs", "reject"], &[]),
    issue("command-base", &["xtce", "yamcs", "reject"], &[]),
    issue("name-scope", &["upward", "local", "reject"], &[]),
    issue("repeat-count", &["xtce", "green-book", "reject"], &[]),
    issue("range-form", &["outside", "inside", "reject"], &[]),
    issue("instance-zero", &["last", "first", "reject"], &[]),
    issue("rounding", &["yamcs", "half-away", "reject"], &[]),
    issue(
        "valid-range",
        &["runtime-error", "accept", "reject"],
        REFUSE_RUNTIME,
    ),
    issue(
        "unlisted-enum",
        &["runtime-error", "accept", "reject"],
        REFUSE_RUNTIME,
    ),
    issue("included-assignment", &["checked", "fixed", "reject"], &[]),
    issue(
        "calibration-precision",
        &["libm", "correctly-rounded", "reject"],
        &[],
    ),
    issue("end-self-sized", &["reject", "after-previous"], &[]),
    issue("end-unsized-container", &["reject", "packet-end"], &[]),
    issue("end-not-last", &["reject", "fit"], &[]),
    // A nextEntry location for an entry whose size only decoding it tells
    // (undefined 55): refused, or read after the entry before it.
    issue("next-self-sized", &["reject", "after-previous"], &[]),
    issue(
        "multi-range-outside",
        &[
            "watch", "warning", "distress", "critical", "severe", "reject",
        ],
        &[],
    ),
    issue("min-conformance", &["one", "min-violations", "reject"], &[]),
    issue("boolean-strings", &["schema", "green-book", "reject"], &[]),
    issue("string-sizes", &["schema", "reject"], &[]),
    issue(
        "enum-number",
        &["label-first", "label", "value-first", "reject"],
        &[],
    ),
    issue("compare-range", &["reject", "truncate"], &[]),
    issue(
        "argument-calibrated",
        &["schema", "green-book", "reject"],
        &[],
    ),
    issue("segment-order", &["msb-first", "lsb-first", "reject"], &[]),
    issue(
        "crc-direction",
        &["cancel", "same", "override", "reject"],
        &[],
    ),
    issue("float-compare", &["double", "encoded", "reject"], &[]),
    issue("enum-order", &["reject", "first-value"], &[]),
    issue("alarm-nesting", &["most-severe", "reject"], &[]),
    issue("check-size", &["low-bits", "reject"], &[]),
    // A 1-bit signed integer (undefined 21): refused, a two's complement
    // one as 0 or -1, or each encoding's own arithmetic.
    issue("signed-one-bit", &["reject", "twos", "arithmetic"], &[]),
    issue("alarm-disabled", &["chosen", "reached", "reject"], &[]),
    issue("negative-size", &["reject", "yamcs"], &[]),
    issue("enum-overlap", &["reject", "first"], &[]),
    issue("string-escapes", &["reject", "c"], &[]),
    issue("alias-refs", &["reject", "namespace"], &[]),
    issue("algorithm-names", &["share", "reject"], &[]),
    issue(
        "algorithm-scope",
        &["reject", "mission", "space-system"],
        &[],
    ),
    issue("external-algorithms", &["reject", "name"], &[]),
    issue("size-range", &["reject", "characters"], &[]),
    // How the JSON initialValue of an array of several dimensions is
    // laid out (ambiguous 18): refused, or arrays inside arrays, the
    // first dimension outermost, as Yamcs reads it.
    issue("json-dimensions", &["reject", "nested"], &[]),
    // How a meta-command's Complete and Execution verifiers combine with
    // its base's (contradictory 66): refused where both give some of
    // one, or as the schema, the specification or the Green Book says.
    issue(
        "verifier-inheritance",
        &["reject", "schema", "specification", "green-book"],
        &[],
    ),
    // Which SpaceSystem an inherited Significance without
    // spaceSystemAtRisk puts at risk (undefined 54): refused where the
    // base is in another SpaceSystem, or the base's or the derived
    // command's.
    issue(
        "space-system-at-risk",
        &["reject", "defining", "issuing"],
        &[],
    ),
    // What number an absolute time is as a MathOperation's operand
    // (undefined 56): refused, or its seconds since its own type's
    // reference time.
    issue("time-operand", &["reject", "type-epoch"], &[]),
    // Which SpaceSystem an inherited Interlock without scopeToSpaceSystem
    // holds back (undefined 58): refused where the base is in another
    // SpaceSystem, or the base's or the derived command's.
    issue("interlock-scope", &["reject", "defining", "issuing"], &[]),
    // How a meta-command's parameters to set combine with its base's
    // (contradictory 75): refused where both give some, or as the
    // specification or the Element Description says.
    issue(
        "parameter-to-set-inheritance",
        &["reject", "specification", "green-book"],
        &[],
    ),
    // A BlockMetaCommand with the name of a meta-command in its SpaceSystem
    // (ambiguous 19): refused, or the names kept apart, a reference then
    // meaning the meta-command.
    issue("block-names", &["reject", "separate"], &[]),
    // A binary initialValue whose size another value gives (incomplete
    // 1): refused, or fitted to the size that value has when the initial
    // values are set, or kept whole where encoding computes the size.
    issue("initial-binary-size", &["reject", "current"], &[]),
    // An array initialValue whose count another value gives (undefined
    // 62): refused, or cut or filled out to the count that value has when
    // the initial values are set, or kept whole where encoding computes
    // the count.
    issue("initial-array-count", &["reject", "current"], &[]),
    // A binary initialValue shorter than its size (incomplete 2): refused,
    // or padded with zeros at the front.
    issue("initial-binary-short", &["reject", "pad"], &[]),
    // A repeated parameter's or argument's initialValue (undefined 64):
    // refused, or every copy starting with it.
    issue("repeat-initial", &["reject", "each"], &[]),
    // The initialValue of an array entry that holds part of the array
    // (undefined 66): refused, or the elements at the part's indices.
    issue("subset-initial", &["reject", "indices"], &[]),
    // lastEntryForThisArrayInstance="true" on a command's array entry
    // (undefined 68), which the schema gives no meaning: refused.
    issue("last-array-entry", &["reject"], &[]),
    // A ParameterSet's ParameterRef, which includes a parameter defined
    // in another SpaceSystem (undefined 69): refused, or the parameter
    // found under its own name in the ParameterRef's SpaceSystem too.
    issue("parameter-set-ref", &["reject", "alias"], &[]),
    // A reference path with a step that is a SpaceSystem's alias rather
    // than its name (undefined 70), which XTCE doesn't say a path may
    // use: refused.
    issue("system-alias-path", &["reject"], &[]),
    // An xs:dateTime value of a time whose ReferenceTime is an OffsetFrom
    // (undefined 15): refused, the only reading so far.
    issue("offset-from-value", &["reject"], &[]),
    // A string type's restrictionPattern (undefined 18): refused, or the
    // string alarms' pattern syntax matching the whole string or a part.
    issue("restriction-pattern", &["reject", "whole", "search"], &[]),
    // A string alarm's matchPattern outside the syntax tcs-xtce reads
    // (undefined 40): refused, the only reading so far.
    issue("alarm-pattern", &["reject"], &[]),
    // BCD and packed BCD that aren't whole bytes (undefined 11): refused,
    // or a size of 4-bit groups, each holding a digit.
    issue("bcd-size", &["reject", "nibbles"], &[]),
    // A calibrated integer type of more than 64 bits (undefined 22):
    // refused, or calibrated in doubles and rounded to the type.
    issue("wide-calibration", &["reject", "double"], &[]),
    // A float size the 1.3 schema says is only valid for other formats,
    // such as a 16-bit TI or a 128-bit IBM float (contradictory 6):
    // refused, or taken as the Green Book, which lists every size for
    // every format, allows.
    issue("float-size", &["reject", "green-book"], &[]),
    // An integer or float type held as a string (undefined 19): refused,
    // or text in the lexical forms of xs:integer and xs:double.
    issue("number-text", &["reject", "xsd"], &[]),
    // A leastSignificantBitFirst value of more than a byte that isn't
    // whole bytes (undefined 3): refused, its bits sent least significant
    // first as one string, or groups of 8 bits from its start, each
    // least significant bit first, ordered as byteOrder says.
    issue("lsb-partial", &["reject", "whole-value", "groups"], &[]),
    // A time held as binary data whose transform algorithms give seconds,
    // with units, a scale or an offset (undefined 15): refused, or the
    // seconds scaled and offset after the transform.
    issue("time-scale-order", &["reject", "after-transform"], &[]),
    // A size or count from a value that isn't an integer (undefined 71):
    // refused, or taken when it is a whole number, decoding and encoding
    // failing with BadSize otherwise.
    issue("size-value", &["reject", "whole"], &[]),
    // A size or count from a value with an IncludeCondition (undefined
    // 72): refused, or decoding and encoding failing with Missing when the
    // value is absent.
    issue("size-absent", &["reject", "runtime-error"], &[]),
    // A ContainerRefEntry to an abstract container others derive from
    // (contradictory 22): refused, the only reading so far.
    issue("dynamic-match", &["reject"], &[]),
    // A checksum field that isn't an uncalibrated unsigned binary integer
    // in whole bytes, most significant bit first (undefined 75): refused,
    // or the check held in the field's raw bits.
    issue("check-field", &["reject", "raw"], &[]),
    // A boolean that chooses an IndirectParameterRefEntry (undefined 33):
    // refused, or its oneStringValue or zeroStringValue as the name.
    issue("indirect-boolean", &["reject", "string"], &[]),
    // An IndirectParameterRefEntry that chooses a checksum field
    // (undefined 76): refused, the only reading so far.
    issue("indirect-checksum", &["reject"], &[]),
    // A criterion or IncludeCondition on a value the packet decodes after
    // it (contradictory 79): refused, the only reading so far.
    issue("forward-condition", &["reject"], &[]),
    // A comparison of a value that may be absent with another value of
    // the packet (undefined 34): refused, absent below every value as
    // with a constant, or false.
    issue("absent-compare", &["reject", "optional", "false"], &[]),
    // A comparison of a whole array or aggregate (undefined 77): refused,
    // or == and != with a value written as a JSON initialValue is.
    issue("compare-whole", &["reject", "json-equal"], &[]),
    // <, <=, > and >= on a boolean, a string or binary data (undefined
    // 78): refused, or in their natural orders.
    issue("order-kinds", &["reject", "natural"], &[]),
    // A comparison of two values of different kinds (undefined 79):
    // refused, the only reading so far.
    issue("compare-kinds", &["reject"], &[]),
    // A criterion on a checksum field (undefined 31): refused, or read on
    // the value the check computes, once the checks are verified or
    // written.
    issue("check-criteria", &["reject", "computed"], &[]),
    // A SizeInBits on a concrete container that others derive from
    // (ambiguous 9): refused, or one size its packet and theirs share.
    issue("inherited-size", &["reject", "shared"], &[]),
    // A container reference or BaseContainer in telemetry that names a
    // meta-command's CommandContainer (contradictory 23): refused, the
    // only reading so far.
    issue("telemetry-command-container", &["reject"], &[]),
    // A CommandContainer of a meta-command without a BaseMetaCommand that
    // extends another meta-command's CommandContainer (undefined 73):
    // refused, or its arguments taken as the extending meta-command's.
    issue(
        "foreign-command-container",
        &["reject", "own-arguments"],
        &[],
    ),
    // A RepeatEntry on a checksum field (undefined 31): refused, the only
    // reading so far.
    issue("repeated-check-field", &["reject"], &[]),
    // A check in a repeated container (undefined 31): refused, or each
    // copy's check covering that copy.
    issue("repeated-check", &["reject", "each-copy"], &[]),
    // A transformed container whose SizeInBits isn't whole bytes, or an
    // included one without a SizeInBits (undefined 30): refused, the only
    // reading so far.
    issue("transform-size", &["reject"], &[]),
    // Transformed data that may not start on a byte boundary (undefined
    // 30): refused, the only reading so far.
    issue("transform-start", &["reject"], &[]),
    // A check from outside a transformed container, on a field inside it,
    // that covers the container's bytes (undefined 74): refused, the only
    // reading so far.
    issue("check-into-transform", &["reject"], &[]),
    // An ErrorDetectCorrect check of a transformed container (undefined
    // 27): its bytes before the transform, as tcs-xtce has always read
    // it, or refused.
    issue("transform-check", &["before", "reject"], &[]),
    // A check on a field in a transformed container whose size varies
    // that covers bytes after the container (undefined 32): refused, the
    // only reading so far.
    issue("check-after-transform", &["reject"], &[]),
    // A CommandContainer of a meta-command with a BaseMetaCommand that
    // extends a container other than its BaseMetaCommand's (undefined 80):
    // refused, or the container it names taken as its only base.
    issue("command-base-other", &["reject", "named"], &[]),
    // Transform algorithms or ErrorDetectCorrect in a base container of a
    // container a command includes or extends (undefined 81): refused,
    // the only reading.
    issue("command-base-check-transform", &["reject"], &[]),
    // An alarm of a value in an array that reads an element of that array
    // by index (undefined 82): refused, the only reading.
    issue("alarm-own-array", &["reject"], &[]),
    // A VariableFrameStream's flag of fewer than 2 bits (undefined 29):
    // refused, the only reading.
    issue("short-flag", &["reject"], &[]),
    // A checksum field split into ParameterSegmentRefEntry segments
    // (undefined 83): refused, or its bits end at the first segment.
    issue("segmented-check", &["reject", "first-segment"], &[]),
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
pub const DEPARTURES: [Departure; 9] = [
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
        tag: "little-endian",
        implementations: &[("yamcs", "c-bit-field")],
        statement: "byteOrder orders a value's bytes, and bitOrder its bits",
    },
    Departure {
        tag: "byte-order-mark",
        implementations: &[("yamcs", "java"), ("spp", "none")],
        statement: "UTF-16 and UTF-32 are prepended with a byte order mark",
    },
    Departure {
        tag: "container-size",
        implementations: &[("yamcs", "unpadded")],
        statement: "a command container's SizeInBits forces its size",
    },
    Departure {
        tag: "name-path",
        implementations: &[("yamcs", "upward")],
        statement: "a relative path names exactly what it points to",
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
];

/// The `--resolve-open` choices of tcs-xtce 0.8 that copied a departure,
/// each with the `--match-implementation` value that does so now.
const MOVED: [(&str, &str); 6] = [
    ("bit-order:ignore", "bit-order:yamcs or bit-order:spp"),
    ("little-endian:yamcs", "little-endian:yamcs"),
    ("byte-order-mark:yamcs", "byte-order-mark:yamcs"),
    ("byte-order-mark:none", "byte-order-mark:spp"),
    ("container-size:none", "container-size:yamcs"),
    ("name-path:yamcs", "name-path:yamcs"),
];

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
/// The message, naming the issue and its other resolutions.
///
/// # Panics
///
/// If the issue is unknown.
pub(crate) fn rejection(tag: &str, where_: &str, what: &str) -> String {
    let is = &ISSUES[Resolutions::index(tag)];
    let others: Vec<&str> = is
        .resolutions
        .iter()
        .copied()
        .filter(|r| *r != "reject")
        .collect();
    let instead = match others.len() {
        0 => String::new(),
        1 => format!(", or give {tag} its other resolution, {}", others[0]),
        _ => format!(
            ", or give {tag} one of its other resolutions, {}",
            others.join(", ")
        ),
    };
    format!(
        "{where_}: {what}. XTCE leaves how to read this open, and \
         --resolve-open {tag}:reject rejects it: change the \
         document{instead}"
    )
}

/// Rejects a document, as an issue's `reject` resolution does, where
/// the issue's readings would give it different results.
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
/// Always Invalid, naming the issue and its other resolutions.
///
/// # Panics
///
/// If the issue is unknown.
pub fn rejected<T>(tag: &str, where_: &str, what: &str) -> Result<T, Error> {
    Err(Error::Invalid(rejection(tag, where_, what).into()))
}

/// Refuses a construct as unsupported, as an issue's `reject` resolution
/// does where tcs-xtce refused the construct as unsupported before the
/// issue had a name, so that `--skip-unsupported` still leaves out what
/// uses it.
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
/// Always Unsupported, naming the issue and its other resolutions.
///
/// # Panics
///
/// If the issue is unknown.
pub fn rejected_unsupported<T>(
    tag: &str,
    where_: &str,
    what: &str,
) -> Result<T, Error> {
    crate::model::unsupported(rejection(tag, where_, what))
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
    /// issue or resolution, a renamed resolution, or a version that is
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
        self.chosen[i] = is.versions[at.min(is.versions.len() - 1)];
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
    /// Invalid, if either is unknown or renamed, naming the ones that
    /// are; if `all` names anything but a version; or if the version is
    /// one [`Resolutions::parse`] refuses.
    pub fn set(&mut self, issue: &str, resolution: &str) -> Result<(), Error> {
        let item = format!("{issue}:{resolution}");
        if let Some((_, now)) = MOVED.iter().find(|(old, _)| *old == item) {
            return Err(invalid(format!(
                "{item} departs from XTCE, so it is no longer a resolution \
                 of something XTCE leaves open: give \
                 --match-implementation {now} instead"
            )));
        }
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
        if let Some((_, new)) =
            is.renamed.iter().find(|(old, _)| *old == resolution)
        {
            return Err(invalid(format!(
                "{issue}:{resolution} was renamed {issue}:{new}; give that"
            )));
        }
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
            if self.given[j] {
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
            "overlap:runtime-error, base-type:yamcs",
            "base-type:green-book",
        ])
        .unwrap();
        assert_eq!(r.changed(), ["overlap:runtime-error"]);
        assert_eq!(r.get("rounding"), "yamcs");
        assert!(r.is("overlap", "runtime-error"));
        for bad in ["overlap=reject", "nope:x", "overlap:maybe"] {
            refused(bad);
        }
    }

    #[test]
    fn every_issue_rejects_and_its_versions_fit() {
        for is in ISSUES {
            assert!(is.resolutions.contains(&"reject"), "{}", is.tag);
            assert!(!is.resolutions.contains(&"refuse"), "{}", is.tag);
            assert_eq!(is.versions.last(), Some(&is.resolutions[0]));
            assert!(is.since <= running_major());
            for v in is.versions {
                assert!(is.resolutions.contains(v), "{}", is.tag);
            }
            for (_, new) in is.renamed {
                assert!(is.resolutions.contains(new), "{}", is.tag);
            }
        }
    }

    #[test]
    fn renamed_names_say_their_new_names() {
        let m = refused("overlap:refuse");
        assert!(m.contains("renamed overlap:runtime-error"), "{m}");
        let m = refused("little-endian:xtce");
        assert!(m.contains("renamed little-endian:reject"), "{m}");
        let m = refused("fixed-value-short:refuse");
        assert!(m.contains("renamed fixed-value-short:reject"), "{m}");
    }

    #[test]
    fn versions_pin_resolutions() {
        let r = Resolutions::parse(["all:tcsxtce-0,overlap:reject"]).unwrap();
        assert_eq!(r.get("valid-range"), "runtime-error");
        assert_eq!(r.get("overlap"), "reject");
        let named = r.named();
        let pinned = "valid-range:tcsxtce-0 (runtime-error)".to_string();
        assert!(named.contains(&pinned));
        assert!(named.contains(&"overlap:reject".into()));
        assert_eq!(r.changed(), ["overlap:reject"]);
        let r = Resolutions::parse(["rounding:half-away,rounding:tcsxtce-0"])
            .unwrap();
        assert_eq!(r.get("rounding"), "yamcs");
        assert_eq!(r.named(), ["rounding:tcsxtce-0 (yamcs)"]);
        let m = refused("rounding:tcsxtce-0.9");
        assert!(m.contains("minor version"), "{m}");
        let m = refused(&format!("rounding:tcsxtce-{}", running_major() + 1));
        assert!(m.contains("newer than this one"), "{m}");
        for bad in ["rounding:tcsxtce-", "rounding:tcsxtce-x", "all:reject"] {
            refused(bad);
        }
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
        r.match_implementations(["name-path:yamcs"]).unwrap();
        assert_eq!(r.departs("bit-order"), Some("ignore"));
        assert_eq!(r.departs("name-path"), Some("upward"));
        assert_eq!(r.departs("container-size"), None);
        assert_eq!(
            r.matched(),
            ["bit-order:yamcs", "bit-order:spp", "name-path:yamcs"]
        );
        // A departure doesn't change the resolutions.
        assert!(r.changed().is_empty());
    }

    #[test]
    fn match_errors_say_what_is_wrong() {
        for (resolve, bad, says) in [
            ("", "bit-order", "is not departure:implementation"),
            ("", "rounding:yamcs", "something XTCE leaves open"),
            ("", "nothing:yamcs", "no departure 'nothing'"),
            ("", "name-path:spp", "its implementations are yamcs"),
            (
                "",
                "byte-order-mark:yamcs,byte-order-mark:spp",
                "depart differently",
            ),
            (
                "little-endian:spp",
                "little-endian:yamcs",
                "given to --resolve-open too",
            ),
        ] {
            let m = unmatched(resolve, bad);
            assert!(m.contains(says), "{bad}: {m}");
            assert!(m.starts_with("--match-implementation: "), "{m}");
        }
    }

    #[test]
    fn moved_resolutions_point_to_the_new_flag() {
        for (old, now) in MOVED {
            let m = refused(old);
            assert!(
                m.contains(&format!("give --match-implementation {now}")),
                "{old}: {m}"
            );
        }
        let m = refused("bit-order:yamcs");
        assert!(m.contains("give it to --match-implementation"), "{m}");
    }
}
