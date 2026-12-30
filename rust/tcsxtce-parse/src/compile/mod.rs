//! The parser's analysis: from the XTCE documents of a mission, as the
//! `tcs-xtce` binding reads them, to the resolved model, as the Python
//! parser's `compile.py` does.
//!
//! A mission may be split across several documents, as Yamcs allows: the
//! root SpaceSystem of each document sits at the top of one tree, so a
//! reference such as `/PUS/pus-tm` in one document can name a container
//! defined in another whose root SpaceSystem is `PUS`.

mod alarms;
pub(crate) mod bind;
mod blocks;
pub(crate) mod checks;
pub(crate) mod commanding;
pub(crate) mod commands;
pub(crate) mod container_segments;
pub(crate) mod containers;
pub mod criteria;
mod exclusive;
pub(crate) mod fit;
mod imports;
pub(crate) mod inherit;
pub(crate) mod json;
pub mod layout;
pub mod mission;
pub(crate) mod number_format;
mod sending;
pub(crate) mod streams;
pub mod types;
pub(crate) mod xtype;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use crate::generated as x;
use crate::xml::XmlElement;

use crate::dump::Shared;
use crate::model::{
    invalid, unsupported, DocumentName, Error, Hook, Issue, Key, Lit, Location,
    Node, Position, Reason, Result, VType,
};
use crate::pyfmt::repr;
use crate::xml::{Lines, Pos};
use xtype::XType;

/// The start of the names of the AncillaryData kept for tcs-xtce's own
/// use. It defines none, so a document that uses one was written for
/// something tcs-xtce can't do, and is refused rather than read as if
/// the name were absent.
pub(crate) const OWN_ANCILLARY: &str = "tcs-xtce.";
/// What the refusal of a Yamcs extension to XTCE says after naming it.
pub(crate) const YAMCS_EXTENSION: &str = "is not supported (a Yamcs extension \
                                   to XTCE; see Extensions to XTCE in \
                                   other implementations)";
/// The parameter a document written for Yamcs names as a string's
/// Variable size when its LeadingSize or TerminationChar alone gives the
/// size, a name for no parameter.
pub(crate) const YAMCS_IGNORE: &str = "_yamcs_ignore";

/// The elements whose content the SpaceSystems' walk for AncillaryData
/// kept for tcs-xtce leaves to the compiling of each item within them,
/// where `--skip-unsupported` skips only that item: types, parameters,
/// meta-commands (with BlockMetaCommands), containers, streams and
/// messages.
const ITEM_SETS: [&str; 8] = [
    "ArgumentTypeSet",
    "CommandContainerSet",
    "ContainerSet",
    "Message",
    "MetaCommandSet",
    "ParameterSet",
    "ParameterTypeSet",
    "StreamSet",
];

/// AncillaryData kept for tcs-xtce's own use, found by [`own_ancillary`].
struct OwnAncillary {
    /// Its name.
    name: String,
    /// The local names of the elements between the element walked and
    /// its AncillaryDataSet, outermost first; empty for the element's own
    /// AncillaryDataSet.
    within: Vec<String>,
    /// The names of the SpaceSystems that hold it, from the document's
    /// root down, where the element walked is a SpaceSystem; empty
    /// otherwise.
    space_system: Vec<String>,
}

/// Finds the first AncillaryData whose name starts with
/// [`OWN_ANCILLARY`] in an element and everything within it, written out
/// as XML by the binding, so that every kind of element that may hold an
/// AncillaryDataSet is looked in without naming each.
///
/// # Arguments
///
/// * `write`  - Writes the element as XML.
/// * `skip`   - The local names of elements not to look within.
/// * `where_` - What the element is, for error messages.
///
/// # Returns
///
/// The AncillaryData, if there is one.
///
/// # Errors
///
/// Invalid, if the element can't be written as XML, as one the binding
/// read always can.
fn own_ancillary(
    write: &dyn Fn(&mut crate::xml::Writer<'_>) -> crate::xml::Result<()>,
    skip: &[&str],
    where_: &str,
) -> Result<Option<OwnAncillary>> {
    use crate::xml::{unescape, Event, Reader, Writer};
    let internal = |e: crate::xml::Error| {
        Error::Invalid(
            format!("{where_}: it can't be written as XML: {}", e.message)
                .into(),
        )
    };
    let mut buf = crate::Buffer::new();
    let mut w = Writer::new(&mut buf, false);
    write(&mut w).map_err(internal)?;
    w.finish();
    let text = crate::xml::decode(buf.as_bytes()).map_err(internal)?;
    let mut r = Reader::new(&text).map_err(internal)?;
    // The open elements, each with whether it is skipped, from the root.
    let mut open: Vec<(String, bool)> = Vec::new();
    let mut space_system: Vec<String> = Vec::new();
    let mut tag = r.root().map_err(internal)?;
    loop {
        let name = tag.local_name().to_string();
        let attr = |want: &str| -> Option<String> {
            tag.attrs()
                .filter_map(|a| a.ok())
                .find(|(k, _)| *k == want)
                .and_then(|(_, v)| unescape(v, true).ok())
                .map(|v| v.into_owned())
        };
        let skipped = open.last().is_some_and(|o| o.1)
            || (!open.is_empty() && skip.contains(&name.as_str()));
        if name == "SpaceSystem" && !skipped {
            space_system.push(attr("name").unwrap_or_default());
        }
        if name == "AncillaryData" && !skipped {
            let found = attr("name").unwrap_or_default();
            if found.starts_with(OWN_ANCILLARY) {
                // Between the element walked, or the innermost
                // SpaceSystem, and the AncillaryDataSet.
                let from = open
                    .iter()
                    .rposition(|o| o.0 == "SpaceSystem")
                    .unwrap_or(0);
                let to = open.len().saturating_sub(1);
                return Ok(Some(OwnAncillary {
                    name: found,
                    within: open[(from + 1).min(to)..to]
                        .iter()
                        .map(|o| o.0.clone())
                        .collect(),
                    space_system,
                }));
            }
        }
        open.push((name, skipped));
        // The next start tag, closing the elements that end first.
        loop {
            match r.next_event().map_err(internal)? {
                Event::Start(t) => {
                    tag = t;
                    break;
                }
                Event::End => {
                    if let Some((n, skipped)) = open.pop() {
                        if n == "SpaceSystem" && !skipped {
                            space_system.pop();
                        }
                    }
                    if open.is_empty() {
                        return Ok(None);
                    }
                }
                Event::Text(_) => {}
            }
        }
    }
}

/// Says whether a telemetry algorithm's InputSet has any inputs.
///
/// # Arguments
///
/// * `set` - The InputSet, if it has one.
///
/// # Returns
///
/// Whether it has one with an input.
pub(crate) fn has_inputs(set: Option<&x::InputSetType>) -> bool {
    set.is_some_and(|s| !s.items.is_empty())
}

/// Refuses a container's expected rate whose minimumValue is above its
/// maximumValue, in its DefaultRateInStream or any RateInStream, under
/// `--resolve-open rate-bounds-order:reject`, its only resolution
/// (incomplete 39): every rate would be both too low and too high, so the
/// bounds can't both be what was meant, and nothing says which is wrong.
/// tcs-xtce reads the rates for nothing else.
///
/// # Arguments
///
/// * `default` - The container's DefaultRateInStream, if it has one.
/// * `set`     - Its RateInStreamSet, if it has one.
/// * `where_`  - What the container is, for error messages.
///
/// # Errors
///
/// Unsupported, naming `rate-bounds-order`, for the first such rate.
pub(crate) fn refuse_rate_bounds(
    default: Option<&x::RateInStreamType>,
    set: Option<&x::RateInStreamSetType>,
    where_: &str,
) -> Result<()> {
    let each = default
        .map(|r| ("its DefaultRateInStream", r.minimum_value, r.maximum_value))
        .into_iter()
        .chain(
            set.iter().flat_map(|s| s.rate_in_stream.iter()).map(|r| {
                ("its RateInStream", r.minimum_value, r.maximum_value)
            }),
        );
    for (what, lo, hi) in each {
        let (Some(lo), Some(hi)) = (lo, hi) else {
            continue;
        };
        if lo > hi {
            let (mut low, mut high) = (String::new(), String::new());
            tcsxtce::value::format_double(lo, &mut low);
            tcsxtce::value::format_double(hi, &mut high);
            return crate::resolve::rejected_only(
                "rate-bounds-order",
                where_,
                &format!(
                    "{what} has minimumValue {low} above its maximumValue \
                     {high}, so that every rate would be both too low and \
                     too high, and nothing in XTCE says which bound is \
                     meant (incomplete 39); give a minimumValue no larger \
                     than the maximumValue"
                ),
            );
        }
    }
    Ok(())
}

/// Refuses the AncillaryData kept for tcs-xtce's own use, any whose name
/// starts with `tcs-xtce.`, in an element or anywhere within it. Other
/// AncillaryData is ignored, as XTCE says.
///
/// # Arguments
///
/// * `write`  - Writes the element as XML, as the binding does.
/// * `where_` - What the element is, for error messages.
///
/// # Errors
///
/// Unsupported, naming the first such AncillaryData and the elements
/// within the element that hold it.
pub(crate) fn refuse_own_ancillary(
    write: &dyn Fn(&mut crate::xml::Writer<'_>) -> crate::xml::Result<()>,
    where_: &str,
) -> Result<()> {
    match own_ancillary(write, &[], where_)? {
        Some(d) => unsupported(format!(
            "{where_}: {}",
            own_ancillary_text(&d.name, &d.within)
        )),
        None => Ok(()),
    }
}

/// Says that AncillaryData kept for tcs-xtce isn't supported.
///
/// # Arguments
///
/// * `name`   - The AncillaryData's name.
/// * `within` - The local names of the elements that hold it within the
///              item, outermost first; empty for the item's own.
///
/// # Returns
///
/// The words, without the item, the elements that hold it first.
fn own_ancillary_text(name: &str, within: &[String]) -> String {
    let inside = if within.is_empty() {
        String::new()
    } else {
        format!("in its {}: ", within.join("/"))
    };
    format!(
        "{inside}AncillaryData {name} is not supported (names starting \
         {OWN_ANCILLARY} are kept for tcs-xtce, which defines none)"
    )
}

/// Lists the keys a reference may name, in the order they are tried:
/// an absolute path names one under each reading of `absolute-path`
/// (undefined 101), the first name after `/` a root's under `root-named`
/// and a SpaceSystem's within the root of `cur`'s tree under
/// `root-implied`, and both, in that order, under `reject`; an
/// unqualified name is looked for in the SpaceSystem it is written in,
/// then, if `upward_names`, in each one that encloses it; a relative path
/// is taken from that SpaceSystem, then, if `upward_paths` and it doesn't
/// start with `.` or `..`, from each one that encloses it, up to the top.
///
/// # Arguments
///
/// * `r`            - The reference, trimmed.
/// * `cur`          - The key of the SpaceSystem it is written in; empty
///                    for the top of the tree, where an absolute path is
///                    read as `root-named` reads it.
/// * `upward_names` - Whether unqualified names are looked for upward.
/// * `upward_paths` - Whether relative paths are looked for upward.
/// * `absolute`     - The reading of `absolute-path`: `reject`,
///                    `root-named` or `root-implied`.
///
/// # Returns
///
/// The keys, the first to try first.
pub(crate) fn candidates_with(
    r: &str,
    cur: &[String],
    upward_names: bool,
    upward_paths: bool,
    absolute: &str,
) -> Vec<Key> {
    let parts: Vec<&str> = r.split('/').collect();
    let mut out = Vec::new();
    if r.starts_with('/') {
        let named: Key = parts[1..]
            .iter()
            .filter(|p| !p.is_empty())
            .map(|p| p.to_string())
            .collect();
        let implied = cur.first().map(|root| {
            let mut k = vec![root.clone()];
            k.extend(named.iter().cloned());
            k
        });
        match (absolute, implied) {
            ("root-implied", Some(implied)) => out.push(implied),
            ("reject", Some(implied)) => {
                out.push(named);
                out.push(implied);
            }
            _ => out.push(named),
        }
    } else if parts.len() == 1 {
        let top = if upward_names { 1 } else { cur.len().max(1) };
        for i in (top..=cur.len()).rev() {
            out.push(child(&cur[..i], r));
        }
    } else {
        let starts: Vec<&[String]> =
            if matches!(parts[0], "." | "..") || !upward_paths {
                vec![cur]
            } else {
                (0..=cur.len()).rev().map(|i| &cur[..i]).collect()
            };
        for start in starts {
            let mut base: Vec<String> = start.to_vec();
            for p in &parts[..parts.len() - 1] {
                if *p == ".." {
                    base.pop();
                } else if !p.is_empty() && *p != "." {
                    base.push(p.to_string());
                }
            }
            base.push(parts[parts.len() - 1].to_string());
            out.push(base);
        }
    }
    out
}

/// What looking a reference up under `--resolve-open name-scope`
/// (contradictory 29), `path-scope` (undefined 91) and `absolute-path`
/// (undefined 101) finds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Scoped<T> {
    /// It names this, as the readings resolve it.
    Found(T),
    /// It names this only from a SpaceSystem enclosing the one it is
    /// written in, or is an absolute path that names something under one
    /// reading of where it starts, which the issue's `reject` reading
    /// refuses, since the readings differ on it.
    Refused {
        /// The issue that refuses it: `name-scope` for an unqualified
        /// name, `path-scope` for a relative path, `absolute-path` for an
        /// absolute one.
        tag: &'static str,
        /// The keys tried: for `name-scope` and `path-scope`, the last
        /// the one it was found at, one SpaceSystem up from the
        /// reference's for each before it; for `absolute-path`, the key
        /// under `root-named`, then the key under `root-implied`.
        tried: Vec<Key>,
        /// What it names there.
        value: T,
    },
    /// It names nothing.
    Missing(
        /// The keys tried, in order.
        Vec<Key>,
    ),
}

/// Looks a reference up as the parser does, under the readings of
/// `--resolve-open name-scope` (contradictory 29), `path-scope`
/// (undefined 91) and `absolute-path` (undefined 101): an unqualified
/// name is looked for in each SpaceSystem enclosing the one it is written
/// in too, unless `name-scope` is `local`, and a relative path not
/// starting with `.` or `..` from each enclosing SpaceSystem, unless
/// `path-scope` is `exact`; under `reject`, either found only so is
/// refused. An absolute path starts at a root named by its first name
/// under `absolute-path:root-named`, and within the root of `cur`'s tree
/// under `root-implied`; under `reject`, one that names something under
/// either is refused. The parser's references, its run-time lookups and
/// the editor's all look up through this, so that they agree.
///
/// # Arguments
///
/// * `r`          - The reference, trimmed.
/// * `cur`        - The key of the SpaceSystem it is written in.
/// * `name_scope` - The reading of `name-scope`: `reject`, `upward` or
///                  `local`.
/// * `path_scope` - The reading of `path-scope`: `reject`, `exact` or
///                  `upward`.
/// * `absolute`   - The reading of `absolute-path`: `reject`,
///                  `root-named` or `root-implied`.
/// * `found`      - Gives what a key names, if anything.
///
/// # Returns
///
/// What the first key that names something names, whether the readings
/// refuse it, or that none names anything.
pub fn scoped<T>(
    r: &str,
    cur: &[String],
    name_scope: &str,
    path_scope: &str,
    absolute: &str,
    mut found: impl FnMut(&Key) -> Option<T>,
) -> Scoped<T> {
    let upward_names = name_scope != "local";
    let upward_paths = path_scope != "exact";
    let unqualified = !r.contains('/');
    let tries = candidates_with(r, cur, upward_names, upward_paths, absolute);
    if r.starts_with('/') && tries.len() == 2 {
        // absolute-path:reject: what either reading names, the readings
        // differ on, as the two keys differ.
        let mut first = None;
        for key in &tries {
            if let Some(v) = found(key) {
                first.get_or_insert(v);
            }
        }
        return match first {
            Some(value) => Scoped::Refused {
                tag: "absolute-path",
                tried: tries,
                value,
            },
            None => Scoped::Missing(tries),
        };
    }
    for (i, key) in tries.iter().enumerate() {
        let Some(value) = found(key) else {
            continue;
        };
        let tag = match unqualified {
            _ if i == 0 => None,
            true if name_scope == "reject" => Some("name-scope"),
            false if path_scope == "reject" => Some("path-scope"),
            _ => None,
        };
        return match tag {
            Some(tag) => Scoped::Refused {
                tag,
                tried: tries[..=i].to_vec(),
                value,
            },
            None => Scoped::Found(value),
        };
    }
    Scoped::Missing(tries)
}

/// Words the refusal of a reference [`scoped`] gives, for the parser's
/// message and the editor's alike.
///
/// # Arguments
///
/// * `tag`   - The issue that refuses it, as [`Scoped::Refused`] gives it.
/// * `what`  - What it names, such as `parameter`, for the message.
/// * `r`     - The reference.
/// * `cur`   - The key of the SpaceSystem it is written in.
/// * `tried` - The keys tried, as [`Scoped::Refused`] gives them: for
///             `path-scope`, one SpaceSystem up from `cur` for each before
///             the last; for `absolute-path`, the key under each reading;
///             unused for `name-scope`.
/// * `key`   - The key of what it names.
///
/// # Returns
///
/// The message, naming the setting that relaxes it, marked as
/// [`crate::setting`] describes: [`crate::setting::render`] names it in a
/// front end's terms.
///
/// # Panics
///
/// If `tag` isn't `name-scope`, `path-scope` or `absolute-path`, or is
/// `path-scope` and `tried` is empty, or `absolute-path` and `tried`
/// doesn't hold two keys.
pub fn scope_refusal(
    tag: &str,
    what: &str,
    r: &str,
    cur: &[String],
    tried: &[Key],
    key: &[String],
) -> String {
    let where_ = format!("{what} reference {} in {}", repr(r), qname(cur));
    match tag {
        "name-scope" => crate::resolve::rejection(
            tag,
            &where_,
            &format!(
                "it names {} in an enclosing SpaceSystem, which one reading \
                 looks in and another doesn't (contradictory 29)",
                qname(key)
            ),
        ),
        "path-scope" => {
            // The i-th SpaceSystem up from cur, or the top of the tree,
            // above every root, for the last.
            let i = tried.len().checked_sub(1).expect("a key tried");
            let from = if i < cur.len() {
                format!("SpaceSystem {}", qname(&cur[..cur.len() - i]))
            } else {
                "the top of the tree".to_string()
            };
            crate::resolve::rejection(
                tag,
                &where_,
                &format!(
                    "from {} it names nothing, but from {from}, which \
                     encloses it, it names {}; one reading looks for a \
                     relative path from each enclosing SpaceSystem and \
                     another doesn't (undefined 91)",
                    qname(cur),
                    qname(key)
                ),
            )
        }
        "absolute-path" => {
            let [named, implied] = tried else {
                panic!("absolute-path tries two keys, not {}", tried.len());
            };
            crate::resolve::rejection(
                tag,
                &where_,
                &format!(
                    "it is an absolute path, and XTCE doesn't say whether \
                     the first name after / is a root SpaceSystem's or one \
                     within the root (undefined 101): read the first way \
                     it is {}, read the second way, from {}, the root of \
                     its own document, it is {}, and the two don't name \
                     the same thing; name it by a relative path, with .. \
                     to go up, instead",
                    qname(named),
                    qname(&cur[..1]),
                    qname(implied)
                ),
            )
        }
        _ => panic!("{tag} is not a scope issue"),
    }
}

/// Writes a key as a qualified name.
///
/// # Arguments
///
/// * `key` - The key.
///
/// # Returns
///
/// `/` and its parts joined by `/`.
pub(crate) fn qname(key: &[String]) -> String {
    format!("/{}", key.join("/"))
}

/// Makes a key from a qualified name, as [`qname`] gives it.
///
/// # Arguments
///
/// * `name` - The qualified name.
///
/// # Returns
///
/// The key.
pub(crate) fn unqname(name: &str) -> Key {
    name.trim_start_matches('/')
        .split('/')
        .map(String::from)
        .collect()
}

/// Appends a name to a key.
///
/// # Arguments
///
/// * `path` - The key of a SpaceSystem.
/// * `name` - The name.
///
/// # Returns
///
/// The key of the name in that SpaceSystem.
pub(crate) fn child(path: &[String], name: &str) -> Key {
    let mut k = path.to_vec();
    k.push(name.to_string());
    k
}

/// Reads a number written in XML Schema 1.0's form for an `xs:double`,
/// refusing a finite one too large for a double unless `--resolve-open
/// double-overflow:infinity` reads it as an infinity of its sign
/// (undefined 99). `INF`, `-INF` and `NaN` are read under either.
///
/// # Arguments
///
/// * `s`       - The text, as written.
/// * `resolve` - The resolutions of the issues XTCE leaves open.
/// * `where_`  - Where it is written, for the message.
///
/// # Returns
///
/// Its value, or `None` if it isn't in that form.
///
/// # Errors
///
/// Unsupported, under `double-overflow:reject`, the default, for a
/// finite number too large for a double.
pub(crate) fn xs_double(
    s: &str,
    resolve: &crate::resolve::Resolutions,
    where_: &str,
) -> Result<Option<f64>> {
    let Some(x) = tcsxtce::numtext::xs_double(s) else {
        return Ok(None);
    };
    if tcsxtce::numtext::double_overflowed(s, x)
        && !resolve.is("double-overflow", "infinity")
    {
        return unsupported(crate::resolve::double_overflow(where_, s));
    }
    Ok(Some(x))
}

/// Reads a number written in XML Schema 1.0's form for an `xs:decimal`
/// (an optional sign, then digits with at most one decimal point, and at
/// least one digit) as a 64-bit float. An `xs:decimal` is exact and has
/// no infinity, so one too large for a double is refused, never read as
/// an infinity; one with more digits than a double keeps is rounded to
/// the nearest double, as any number read into one is.
///
/// # Arguments
///
/// * `s`      - The text, without the white space around it.
/// * `what`   - What the text is, for the message, such as "the seconds
///              of duration 'PT5S'".
/// * `where_` - Where it is written, for the message.
///
/// # Returns
///
/// Its value, or `None` if it isn't in that form.
///
/// # Errors
///
/// Invalid, if it is too large to hold as a double.
pub(crate) fn xs_decimal(
    s: &str,
    what: &str,
    where_: &str,
) -> Result<Option<f64>> {
    let digits = s.strip_prefix(['+', '-']).unwrap_or(s);
    let (int, frac) = digits.split_once('.').unwrap_or((digits, ""));
    let all_digits = |d: &str| d.bytes().all(|c| c.is_ascii_digit());
    if (int.is_empty() && frac.is_empty())
        || !all_digits(int)
        || !all_digits(frac)
    {
        return Ok(None);
    }
    let Some(x) = tcsxtce::numtext::xs_double(s) else {
        return Ok(None);
    };
    if tcsxtce::numtext::double_overflowed(s, x) {
        return invalid(format!(
            "{where_}: {what} is {}, which is too large to hold as a \
             64-bit float: it is beyond {}; write a smaller number",
            repr(s),
            tcsxtce::numtext::DOUBLE_MAX_TEXT
        ));
    }
    Ok(Some(x))
}

/// Reads an unsigned integer written only in the digits of a base, as
/// XML Schema's forms of a number write one, and nothing else: no sign,
/// prefix, space or `_`, which Python's `int()` takes.
///
/// # Arguments
///
/// * `s`     - The text.
/// * `radix` - The base: 2, 8, 10 or 16.
///
/// # Returns
///
/// The integer, or `None` if the text is empty or has anything but the
/// base's digits.
pub(crate) fn plain_digits(s: &str, radix: u32) -> Option<num_bigint::BigInt> {
    if s.is_empty() || !s.chars().all(|c| c.is_digit(radix)) {
        return None;
    }
    num_bigint::BigInt::parse_bytes(s.as_bytes(), radix)
}

/// Checks a name against the schema's `NameType`, whose pattern
/// `[^.\[\]:/ \t]+`, on a `normalizedString`, allows every character
/// but `.`, `[`, `]`, `:`, `/`, space and tab, and at least one. A
/// carriage return and a line feed are refused too, as the
/// `normalizedString` turns them into spaces before the pattern applies.
/// Other white space, such as U+00A0 and U+2003, is allowed.
///
/// # Arguments
///
/// * `name`   - The name.
/// * `where_` - What has it, for the message.
///
/// # Errors
///
/// Invalid, if the schema doesn't allow the name.
pub(crate) fn check_name(name: &str, where_: &str) -> Result<()> {
    let bad = |c: char| ".[]:/ \t\r\n".contains(c);
    if name.is_empty() || name.chars().any(bad) {
        return invalid(format!(
            "{where_}: name {} is not an XTCE name, which has no '.', '[', \
             ']', ':', '/', space, tab or line break",
            repr(name)
        ));
    }
    Ok(())
}

/// Checks a name that the schema's `NameType` allows against the
/// narrower set the specification's "Note on Names" gives, under
/// `--resolve-open name-characters:reject` (contradictory 32).
///
/// # Arguments
///
/// * `resolve` - How what XTCE leaves open is resolved.
/// * `name`    - The name.
/// * `where_`  - What has it, for the message.
///
/// # Errors
///
/// Unsupported, under `name-characters:reject`, if it has a character
/// the schema allows but the specification's text doesn't.
pub(crate) fn check_name_characters(
    resolve: &crate::resolve::Resolutions,
    name: &str,
    where_: &str,
) -> Result<()> {
    if !resolve.is("name-characters", "reject") {
        return Ok(());
    }
    // The text allows "numeric, a-z letters, underscores, hyphens, or
    // backslashes" (XTCE 1.2 specification, p. 5). Letters of either case are
    // taken as its: read literally, "a-z" would refuse nearly every document.
    let narrow = |c: &char| c.is_ascii_alphanumeric() || "_-\\".contains(*c);
    let Some(c) = name.chars().find(|c| !narrow(c)) else {
        return Ok(());
    };
    crate::resolve::rejected(
        "name-characters",
        where_,
        &format!(
            "name {} has the character {}, which the schema's NameType \
             allows but the specification's \"Note on Names\" doesn't, as \
             it allows only letters, digits, '_', '-' and '\\' \
             (contradictory 32): rename it",
            repr(name),
            repr(&c.to_string())
        ),
    )
}

/// A name a definition has, kept from indexing, before the resolutions
/// are known, for [`check_name_characters`] once they are.
#[derive(Debug, Clone)]
pub(crate) struct GivenName {
    /// The name.
    pub(crate) name: String,
    /// What has it, for the message.
    pub(crate) where_: String,
    /// The key of the SpaceSystem or definition it is in, to say where.
    pub(crate) key: Key,
    /// Where its element starts.
    pub(crate) at: Pos,
}

/// The names each of XTCE's keys (the `xs:key` constraints on a
/// SpaceSystem) has seen in one SpaceSystem.
#[derive(Default)]
struct Names {
    /// What a key names, plural, -> each name seen and where the element
    /// that has it starts.
    seen: HashMap<&'static str, HashMap<String, Pos>>,
    /// Each name given, in the order seen.
    given: Vec<GivenName>,
}

impl Names {
    /// Checks that no other definition of a key in a SpaceSystem has a
    /// name, and records it.
    ///
    /// # Arguments
    ///
    /// * `c`    - The parser, which says where definitions are.
    /// * `path` - The SpaceSystem's key.
    /// * `what` - What the key names, plural, for the message.
    /// * `name` - The definition's name.
    /// * `at`   - Where the definition's element starts.
    ///
    /// # Returns
    ///
    /// The definition's key.
    ///
    /// # Errors
    ///
    /// Invalid, if another has the name, saying where both are, or it is
    /// no XTCE name.
    fn unique(
        &mut self,
        c: &Compiler<'_>,
        path: &[String],
        what: &'static str,
        name: &str,
        at: Pos,
    ) -> Result<Key> {
        let where_ = format!("SpaceSystem {}", qname(path));
        check_name(name, &where_).map_err(|e| c.locate(e, path, at))?;
        self.given.push(GivenName {
            name: name.to_string(),
            where_: where_.clone(),
            key: path.to_vec(),
            at,
        });
        let seen = self.seen.entry(what).or_default();
        if let Some(&first) = seen.get(name) {
            return Err(c.duplicate(
                (c.doc_of(path), first),
                (c.doc_of(path), at),
                &format!("{where_}: two {what} are named {}", repr(name)),
            ));
        }
        seen.insert(name.to_string(), at);
        Ok(child(path, name))
    }
}

/// A table of definitions by key that keeps the order they were first
/// added in, as a Python dictionary does: adding a key again replaces its
/// value where it stands.
#[derive(Debug)]
pub(crate) struct Table<V> {
    /// The keys, in order.
    keys: Vec<Key>,
    /// Each key's value.
    map: HashMap<Key, V>,
    /// Each key's place in `keys`.
    pos: HashMap<Key, usize>,
}

impl<V> Default for Table<V> {
    fn default() -> Self {
        Table {
            keys: Vec::new(),
            map: HashMap::new(),
            pos: HashMap::new(),
        }
    }
}

impl<V> Table<V> {
    /// Adds a definition, or replaces one.
    ///
    /// # Arguments
    ///
    /// * `key`   - Its key.
    /// * `value` - The definition.
    pub(crate) fn insert(&mut self, key: Key, value: V) {
        if self.map.insert(key.clone(), value).is_none() {
            self.pos.insert(key.clone(), self.keys.len());
            self.keys.push(key);
        }
    }

    /// Adds a definition unless the key has one already.
    ///
    /// # Arguments
    ///
    /// * `key`   - Its key.
    /// * `value` - The definition.
    pub(crate) fn set_default(&mut self, key: Key, value: V) {
        if !self.map.contains_key(&key) {
            self.insert(key, value);
        }
    }

    /// Says whether a key has a definition.
    ///
    /// # Arguments
    ///
    /// * `key` - The key.
    ///
    /// # Returns
    ///
    /// Whether it has.
    pub(crate) fn contains(&self, key: &[String]) -> bool {
        self.map.contains_key(key)
    }

    /// Gives a key's definition.
    ///
    /// # Arguments
    ///
    /// * `key` - The key.
    ///
    /// # Returns
    ///
    /// The definition, if it has one.
    pub(crate) fn get(&self, key: &[String]) -> Option<&V> {
        self.map.get(key)
    }

    /// Gives a key's place in the order.
    ///
    /// # Arguments
    ///
    /// * `key` - The key.
    ///
    /// # Returns
    ///
    /// Its place, if it has a definition.
    pub(crate) fn position(&self, key: &[String]) -> Option<usize> {
        self.pos.get(key).copied()
    }

    /// Lists the keys in order.
    ///
    /// # Returns
    ///
    /// The keys.
    pub(crate) fn keys(&self) -> &[Key] {
        &self.keys
    }

    /// Lists the definitions in order.
    ///
    /// # Returns
    ///
    /// Each key and its definition.
    pub(crate) fn iter(&self) -> impl Iterator<Item = (&Key, &V)> {
        self.keys.iter().map(|k| (k, &self.map[k]))
    }
}

impl Compiler<'_> {
    /// Adds a node to its base's children in document order, which
    /// decoding tries them in, wherever it is compiled: a node is compiled
    /// when one derived from it is, which may come before it. Messages,
    /// added once every container is, come after them.
    ///
    /// # Arguments
    ///
    /// * `base` - The base's node.
    /// * `node` - The node.
    /// * `pos`  - Its place in its table, `containers`, `tc_containers`
    ///            or `mcs`.
    /// * `len`  - The number of keys in that table.
    pub(crate) fn adopt(
        &mut self,
        base: &Shared<Node>,
        node: &Shared<Node>,
        pos: usize,
        len: usize,
    ) {
        self.node_pos.insert(node.index(), pos);
        let at = {
            let b = base.get(&self.recs);
            b.children
                .iter()
                .position(|c| {
                    self.node_pos.get(&c.index()).copied().unwrap_or(len) > pos
                })
                .unwrap_or(b.children.len())
        };
        base.get_mut(&mut self.recs).children.insert(at, *node);
    }
}

/// Which table of types a type is in: parameter and argument types are
/// separate namespaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TypeTable {
    /// The parameter types, `ptypes`.
    Param,
    /// The argument types, `atypes`.
    Arg,
}

/// What kind of definition compiling the packets may reach, so that a
/// refusal in one that none reaches is reported as its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Checked {
    /// A parameter type or argument type, of the table it is in.
    Type(TypeTable),
    /// A parameter.
    Param,
    /// A MathAlgorithm or CustomAlgorithm of an AlgorithmSet.
    Algorithm,
    /// A container another includes or extends, of telemetry or of a
    /// CommandContainerSet.
    Container,
    /// A service of a ServiceSet.
    Service,
}

impl Compiler<'_> {
    /// Records that compiling a packet reached a definition, so that a
    /// refusal in it is reported by the packet; checking reaches nothing.
    ///
    /// # Arguments
    ///
    /// * `kind` - What kind of definition it is.
    /// * `key`  - Its key.
    pub(crate) fn reach(&mut self, kind: Checked, key: &[String]) {
        if self.checking
            || self.reached.get(&kind).is_some_and(|s| s.contains(key))
        {
            return;
        }
        self.reached.entry(kind).or_default().insert(key.to_vec());
    }
}

/// A container's BinaryEncoding, if it has one: all that the checks,
/// sizes and transforms of a container, of telemetry or a command, need.
pub(crate) type Bin<'b> = Option<&'b x::ContainerBinaryDataEncodingType>;

/// The parser: the definitions of a mission's documents, indexed by
/// key, and what compiling them has made so far.
pub struct Compiler<'a> {
    /// The root SpaceSystem of each document.
    pub(crate) roots: Vec<&'a x::SpaceSystemType>,
    /// Whether `compile` leaves out what it can't compile.
    pub(crate) skip_unsupported: bool,
    /// How what XTCE leaves open is resolved.
    pub resolve: crate::resolve::Resolutions,
    /// The leap seconds that a date and time written for a time counted
    /// from the TAI, GPS or J2000 epochs is converted with.
    pub leap: crate::leap::LeapTable,
    /// The kinds of behaviour `--allow-behaviour` allows, which a build
    /// without the `behaviour` feature reads without evaluating them
    /// instead of refusing the documents.
    pub allow_behaviour: crate::behaviour::Allowed,
    /// While compiling an entry list under `--resolve-open
    /// end-not-last:fit`: the Fills that end the packet a distance after
    /// an entry located from its end, added at the end of the list.
    pub(crate) tail_fills: Vec<crate::model::Fill>,
    /// The container BinaryEncodings whose SizeInBits places an entry
    /// located from the container's end, each by its address (the
    /// documents outlive the compiler), which `--resolve-open
    /// size-overrun:entries-win` refuses where the entries may run past
    /// the size (the user's decision Q-178-1 E1, 2026-12-30).
    pub(crate) end_placing: HashSet<usize>,
    /// The parameter types: each one's SpaceSystem and definition.
    pub(crate) ptypes: Table<(Key, XType)>,
    /// The parameters.
    pub(crate) params: Table<(Key, &'a x::ParameterType)>,
    /// The argument types.
    pub(crate) atypes: Table<(Key, XType)>,
    /// The keys of the parameter types a CommandMetaData defines, whose
    /// calibrators `--resolve-open command-calibrator` reads as it reads
    /// an argument type's.
    pub(crate) command_ptypes: std::collections::HashSet<Key>,
    /// The sequence containers.
    pub(crate) containers: Table<(Key, &'a x::SequenceContainerType)>,
    /// The messages.
    pub(crate) messages: Table<(Key, &'a x::MessageType)>,
    /// The algorithms.
    pub(crate) algorithms: Table<(Key, &'a x::AlgorithmSetChoice)>,
    /// The streams.
    pub(crate) streams: Table<(Key, &'a x::StreamSetChoice)>,
    /// The services.
    pub(crate) services: Table<(Key, &'a x::ServiceType)>,
    /// Each SpaceSystem's aliases: (its key, a nameSpace, an alias) -> the
    /// keys of what has that alias there.
    pub(crate) aliases: HashMap<(Key, String, String), Vec<Key>>,
    /// The hooks for the custom algorithms used, by (kind, name).
    pub(crate) hooks: HashMap<(String, String), Shared<Hook>>,
    /// The order the hooks were made in.
    pub(crate) hook_order: Vec<Shared<Hook>>,
    /// The hooks whose inputs a use has given, which later uses must
    /// match.
    pub(crate) shaped: HashSet<Shared<Hook>>,
    /// The first definition of each algorithm written in place, by the
    /// name [`Compiler::algorithm`] gives it.
    pub(crate) in_place: HashMap<String, Defined>,
    /// The first definition of each algorithm name as written, whatever
    /// SpaceSystem it is in.
    pub(crate) by_name: HashMap<String, Defined>,
    /// Each external algorithm, as [`external_names`] writes it, with
    /// the algorithm it is given for and where.
    pub(crate) by_external: HashMap<String, (String, String)>,
    /// The first definition of each algorithm whose ExternalAlgorithmSet
    /// was checked, by the name [`Compiler::algorithm`] gives it: those
    /// written in place and those a verifier, a significance's context or
    /// a transmission constraint names, which are only reported.
    pub(crate) first_external: HashMap<String, Defined>,
    /// The meta-commands.
    pub(crate) mcs: Table<(Key, &'a x::MetaCommandType)>,
    /// The BlockMetaCommands, each with its SpaceSystem's key.
    pub(crate) blocks: Table<(Key, &'a x::BlockMetaCommandType)>,
    /// The MetaCommandRefs, by the key each gives a name in its
    /// SpaceSystem: its SpaceSystem's key, the reference as written, and
    /// where its MetaCommandSet starts.
    pub(crate) mc_refs: Table<(Key, &'a str, Pos)>,
    /// Each MetaCommandRef's key -> the meta-command it imports, chains of
    /// them followed.
    pub(crate) mc_imports: HashMap<Key, Key>,
    /// The ParameterRefs of ParameterSets, in the order found, each with
    /// its SpaceSystem's key.
    pub(crate) param_set_refs: Vec<(Key, &'a x::ParameterRefType)>,
    /// Under `--resolve-open parameter-set-ref:also-here` or `reject`, the
    /// name each ParameterRef gives the parameter it includes in its
    /// SpaceSystem, as a key -> the key of that parameter, chains of them
    /// followed; `reject` refuses a reference that finds one.
    pub(crate) param_imports: HashMap<Key, Key>,
    /// Each BlockMetaCommand with the name of a meta-command in its
    /// SpaceSystem, its own or one a MetaCommandRef gives: its key and
    /// where it starts, for `compile` to judge once the resolutions are
    /// known.
    pub(crate) block_clashes: Vec<(Key, Pos)>,
    /// What the documents allow that generated code can only guess at, a
    /// warning each, once, in the order found.
    pub(crate) warnings: Vec<String>,
    /// Errors in the documents that `compile` refuses whatever
    /// `skip_unsupported` says, in the order found.
    pub(crate) invalid: Vec<Issue>,
    /// Each CommandContainer's meta-command.
    pub(crate) mc_containers: HashMap<Key, Key>,
    /// The key of every SpaceSystem, for a Significance's
    /// spaceSystemAtRisk to name one.
    pub(crate) space_systems: HashSet<Key>,
    /// Each alias a SpaceSystem's AliasSet gives it: the SpaceSystem's
    /// key, the alias's nameSpace and the alias. They name nothing; they
    /// are kept only so that a reference path using one as a step is
    /// refused as such (undefined 70).
    pub(crate) system_aliases: Vec<(Key, String, String)>,
    /// The names of SpaceSystems, definitions and arguments, as indexing
    /// finds them, for [`Compiler::refuse_name_characters`].
    pub(crate) given_names: Vec<GivenName>,
    /// The containers a CommandContainer may include or extend: those of
    /// CommandContainerSets, then telemetry's.
    pub(crate) tc_containers: Table<(Key, &'a x::SequenceContainerType)>,
    /// The types compiled so far.
    pub(crate) vtypes: HashMap<(TypeTable, Key), Arc<VType>>,
    /// The types without a data encoding compiled so far for values only
    /// read or set, never laid out (see `value_vtype`), kept apart from
    /// `vtypes`, whose types packets lay out.
    /// The room given to each string or binary value in it is part of
    /// the key: a parameter's stated room (see `session_room`) makes a
    /// type of its own.
    pub(crate) unencoded: HashMap<(TypeTable, Key, Option<usize>), Arc<VType>>,
    /// Whether the type being compiled is for a value only read or set,
    /// never laid out, which needs no data encoding (see `value_vtype`).
    pub(crate) value_only: bool,
    /// While a type without a data encoding is compiled for a value only
    /// read or set, the room in bytes stated for the parameter it is
    /// compiled for (see `session_room`), given to each string or binary
    /// value in it that nothing else bounds; `None` where none is stated.
    pub(crate) value_room: Option<usize>,
    /// For the run-time codec, the room in bytes the program states for
    /// each parameter, by its qualified name, whose type has no data
    /// encoding and holds a string or binary value that nothing else
    /// bounds: a session variable's (`docs/cvt-design.rst`, D5). Empty
    /// for the generators.
    pub session_room: HashMap<String, usize>,
    /// Whether the run-time codec's mission is read with dynamic
    /// allocations, under which a string or binary value that nothing
    /// bounds starts empty and grows: the last source of room for a
    /// session variable's (D5). False for the generators.
    pub value_dynamic: bool,
    /// Set when a type without a data encoding is refused for a value
    /// only read or set because a string or binary value in it has no
    /// room from any source, for the run-time codec to refuse the
    /// parameter when the mission is read; cleared by whoever reads it.
    pub(crate) unbounded_value: bool,
    /// Set when a type compiled for a value only read or set took a
    /// string's or binary value's room from `value_room`, for the
    /// run-time codec to refuse a room stated for a parameter that
    /// doesn't need it; cleared by whoever reads it.
    pub(crate) room_used: bool,
    /// The types without a data encoding in `unencoded` whose compiling
    /// set `room_used`, so that one found there sets it again.
    pub(crate) room_types: HashSet<(TypeTable, Key, Option<usize>)>,
    /// The most values before the latest that a condition may read from
    /// the current value table (a negative `instance`), as the run-time
    /// codec's `Options::history_depth` states it: each such value is
    /// kept, from the table's making, in a ring that deep.
    pub history_depth: u32,
    /// The last number given to a Local.
    pub(crate) ids: i64,
    /// The aggregates being compiled, to find cycles.
    pub(crate) aggregating: HashSet<(TypeTable, Key)>,
    /// Whether every type, parameter and algorithm is being checked, used
    /// or not, by `check_all`, rather than compiled for a packet.
    pub(crate) checking: bool,
    /// Whether, while checking, a type was refused only because a packet
    /// would lay it out, which nothing does while checking: a type
    /// without an encoding.
    pub(crate) unlaid: bool,
    /// What `check_all` refuses as unsupported, each with what it refused,
    /// for `compile` to refuse where no packet reached it.
    pub(crate) unused_refusals: Vec<(Checked, Key, Reason)>,
    /// What compiling the packets reached, so that a refusal `check_all`
    /// found in it is reported by the packet and not again.
    pub(crate) reached: HashMap<Checked, HashSet<Key>>,
    /// The nodes, by index, refused for the layout of their own entries
    /// (see `reject_layout`): what they hold, not where they
    /// are included, so refused even where nothing includes them.
    pub(crate) layout_refused: HashSet<usize>,
    /// Each document's name and lines, in the order of `roots`, for
    /// saying where in it something is; none, to say nothing of where.
    pub(crate) sources: Vec<SourceDocument>,
    /// Where each node's definition is: its document's place in `roots`
    /// and where its element starts, by the node's index.
    pub(crate) node_at: HashMap<usize, (Option<usize>, Pos)>,
    /// The nodes compiled so far, by key (a message's after `message`).
    pub(crate) nodes: Table<Shared<Node>>,
    /// The nodes in the order they were finished.
    pub(crate) order: Vec<Shared<Node>>,
    /// The ids of the Locals of parameters split into segments, which may
    /// not hold a checksum.
    pub(crate) segmented: HashSet<i64>,
    /// Each ContainerSegmentRefEntry compiled, once: where it is, as
    /// [`Compiler::place`] gives it, the key of the container it is a
    /// segment of, its sizeInBits, and what it is in, for `compile` to
    /// check against the container's size once every container is
    /// compiled.
    pub(crate) container_segments: Vec<(Option<Location>, Key, i64, String)>,
    /// The aggregate of each repeated container compiled so far.
    pub(crate) ctypes: HashMap<Key, Arc<VType>>,
    /// The first copy type compiled for each repeated container whose
    /// entries read values outside it, which is compiled for each
    /// container including it: the origin of the others, whose name they
    /// share.
    pub(crate) copy_origins: HashMap<Key, Arc<VType>>,
    /// The ErrorDetectCorrect of the containers included in the node being
    /// compiled.
    pub(crate) included_checks: Vec<Included<'a>>,
    /// Whether the command entries being compiled are inside an
    /// IncludeCondition, theirs or that of a container including them, so
    /// that the checks of a container they include are made where it
    /// ends, when it is there.
    pub(crate) tc_conditional: bool,
    /// Whether the criteria or inputs being compiled are an alarm's,
    /// which read a checksum field as received: its raw value, which
    /// decoding keeps beside the record's fields.
    pub(crate) received: bool,
    /// The keys of the values of each concrete packet, for
    /// `--resolve-open alarm-reevaluation` (incomplete 17), which asks
    /// whether a parameter comes in a packet without another; filled in
    /// before the packets' alarms are bound.
    pub(crate) packet_values: Vec<HashSet<String>>,
    /// The Mark placed before each segment of a checksum field split into
    /// segments, by the segment's record.
    pub(crate) seg_marks: HashMap<usize, i64>,
    /// The records of the model being built, which its handles are
    /// indices into.
    pub(crate) recs: crate::model::Records,
    /// Each node's own container and its SpaceSystem, whose checks cover
    /// the packet, by the node's address; `None` for one whose checks are
    /// in its Transform.
    pub(crate) node_edc: HashMap<usize, Option<(Bin<'a>, Key)>>,
    /// The containers that others derive from, once found.
    pub(crate) derived: Option<HashSet<Key>>,
    /// The containers reached only as candidates of an included abstract
    /// container, which aren't packets of their own, once found.
    pub(crate) candidates: Option<HashSet<Key>>,
    /// The ErrorDetectCorrect of the containers each node includes, by
    /// the node's address.
    pub(crate) node_included: HashMap<usize, Vec<Included<'a>>>,
    /// The nodes of the containers with an idlePattern other than 0, by
    /// the node's address, which `--resolve-open idle-pattern:reject`
    /// refuses where they may have bits no entry occupies.
    pub(crate) idle: HashSet<usize>,
    /// The argument assignments of each meta-command compiled, by the
    /// node's address.
    pub(crate) node_assign: HashMap<usize, commands::Assign>,
    /// The AllOf criteria that argument assignments to parts of
    /// arguments make among meta-commands' criteria (see
    /// [`commands::Assignment`]), by their records' places: each fixes the
    /// whole value its comparisons compare.
    pub(crate) part_assignments: HashSet<usize>,
    /// The place in its table of each container and meta-command adopted
    /// by its base, by the node's address.
    pub(crate) node_pos: HashMap<usize, usize>,
    /// Each value whose initialValue a packet has fitted to the sizes
    /// other values give it (see [`fit`]), by its Local's place in its
    /// table: the value as read, as the first packet fitted it, and that
    /// packet's key, so that the packets that share it fit it alike.
    pub(crate) fitted: HashMap<usize, (Lit, Lit, String)>,
    /// The qualified names of the parameters the telemetry packet being
    /// compiled lays out, for telling a criterion on a value it decodes
    /// later from one on a value it doesn't hold.
    pub(crate) ahead: HashSet<String>,
    /// Whether the container being compiled as a packet of its own is of
    /// a CommandContainerSet, whose references may name the containers of
    /// CommandContainerSets as well as telemetry's; false for one of
    /// telemetry's, whose references may name only telemetry's.
    pub(crate) tc_family: bool,
    /// Whether the RestrictionCriteria of a container derived from
    /// another are being compiled, against its base's values: a value of
    /// its own entries they compare is refused as `--resolve-open
    /// forward-condition:reject` refuses it, which `decode-then-test`
    /// reads.
    pub(crate) restricting: bool,
    /// The condition being compiled, for the refusal of one that tests a
    /// parameter its packet doesn't carry before it as not yet supported
    /// (undefined 168); `None` while anything else is compiled.
    pub(crate) condition: Option<criteria::CondOf>,
    /// Whether the mission is read for the run-time codec, which reads a
    /// condition's parameter that the packet doesn't hold before it from
    /// the current value table (CVT), as the Green Book reads it
    /// (undefined 168): such a reference becomes a [`TableRead`]. False
    /// for the generators, whose code keeps no table and refuses it
    /// (`docs/cvt-design.rst`, D9).
    ///
    /// [`TableRead`]: crate::model::TableRead
    pub table: bool,
    /// The container or meta-command being compiled, or whose alarms and
    /// ValidityConditions are being bound, that a value read from the
    /// table is recorded against; `None` outside them, where such a
    /// reference is refused as it is without the table.
    pub(crate) table_node: Option<Shared<Node>>,
    /// The values read from the table so far.
    pub(crate) table_reads: Vec<crate::model::TableRead>,
    /// While a command entry's IncludeCondition is compiled, the keys of
    /// the arguments whose entries come after it in the same entry list,
    /// each with, under `--resolve-open forward-condition:given-value`,
    /// the Local its first such entry encodes, made ahead so that the
    /// condition compares the value the program gives (contradictory
    /// 79); `None` under the other readings, or for an entry that is
    /// repeated or holds part of an array. Empty at any other time.
    pub(crate) later_args: HashMap<String, Option<Shared<crate::model::Local>>>,
    /// While a meta-command is compiled, the arguments its entries'
    /// IncludeConditions compare that no entry before the condition, or
    /// after it in its entry list, places (undefined 171), in the order
    /// first met. Once the command is compiled, those that no entry places
    /// at all are refused, or, under `--resolve-open
    /// condition-unplaced-argument:argument-value`, given by the program.
    pub(crate) unplaced: Vec<commands::Unplaced>,
    /// While a meta-command is compiled, the keys of the arguments its
    /// entries, and those of the containers it includes, place.
    pub(crate) args_placed: HashSet<String>,
    /// The keys of the arguments each meta-command's packet places, its
    /// bases' too, by the address of its node.
    pub(crate) placed_by_node: HashMap<usize, HashSet<String>>,
    /// The values an `IndirectParameterRefEntry` may choose, by their
    /// locals' places, which may not be checksum fields (undefined 76).
    pub(crate) chosen: HashSet<usize>,
    /// The check that claims each checksum field, by the field's local's
    /// place: the address of its ErrorDetectCorrect element, which each
    /// packet derived from its container makes again.
    pub(crate) claims: HashMap<usize, usize>,
}

/// The ErrorDetectCorrect of an included container, to compile once the
/// packet is known.
#[derive(Clone)]
pub(crate) struct Included<'a> {
    /// The container's BinaryEncoding.
    pub(crate) container: Bin<'a>,
    /// The SpaceSystem it is defined in.
    pub(crate) path: Key,
    /// The Mark at its start.
    pub(crate) start: i64,
    /// The Mark at its end.
    pub(crate) end: i64,
    /// The values decoded by its end.
    pub(crate) scope: Vec<Shared<crate::model::Local>>,
    /// Its qualified name.
    pub(crate) key: String,
}

impl<'a> Compiler<'a> {
    /// Indexes the definitions of a mission's documents.
    ///
    /// # Arguments
    ///
    /// * `roots`            - The root SpaceSystem of each document.
    /// * `skip_unsupported` - Whether `compile` leaves out what it can't
    ///                        compile instead of failing.
    ///
    /// # Returns
    ///
    /// The parser, with nothing compiled yet.
    ///
    /// # Errors
    ///
    /// Invalid, if two items or documents have the same name.
    pub fn new(
        roots: Vec<&'a x::SpaceSystemType>,
        skip_unsupported: bool,
    ) -> Result<Self> {
        Self::with_sources(roots, skip_unsupported, Vec::new())
    }

    /// Indexes the definitions of a mission's documents, saying where in
    /// them any issue is, as `compile` does.
    ///
    /// # Arguments
    ///
    /// * `roots`            - The root SpaceSystem of each document.
    /// * `skip_unsupported` - Whether `compile` leaves out what it can't
    ///                        compile instead of failing.
    /// * `sources`          - Each document's name and lines, in the order
    ///                        of `roots`, as `sources` holds them.
    ///
    /// # Returns
    ///
    /// The parser, with nothing compiled yet.
    ///
    /// # Errors
    ///
    /// Invalid, if two items or documents have the same name.
    pub fn with_sources(
        roots: Vec<&'a x::SpaceSystemType>,
        skip_unsupported: bool,
        sources: Vec<SourceDocument>,
    ) -> Result<Self> {
        Self::set_up(roots, skip_unsupported, sources).map_err(|e| match e {
            Error::Invalid(m) => issues_found(&m.into_issues()),
            e => e,
        })
    }

    /// Makes a parser for [`Compiler::with_sources`], whose issues it
    /// lists as `compile` lists its own.
    ///
    /// # Arguments
    ///
    /// * `roots`            - The root SpaceSystem of each document.
    /// * `skip_unsupported` - Whether `compile` leaves out what it can't
    ///                        compile instead of failing.
    /// * `sources`          - Each document's name and lines.
    ///
    /// # Returns
    ///
    /// The parser, with nothing compiled yet.
    ///
    /// # Errors
    ///
    /// As [`Compiler::new`]'s, an issue alone.
    fn set_up(
        roots: Vec<&'a x::SpaceSystemType>,
        skip_unsupported: bool,
        sources: Vec<SourceDocument>,
    ) -> Result<Self> {
        let mut c = Compiler {
            roots,
            skip_unsupported,
            resolve: crate::resolve::Resolutions::default(),
            leap: crate::leap::LeapTable::default(),
            allow_behaviour: crate::behaviour::Allowed::NONE,
            tail_fills: Vec::new(),
            end_placing: HashSet::new(),
            ptypes: Table::default(),
            params: Table::default(),
            atypes: Table::default(),
            command_ptypes: std::collections::HashSet::new(),
            containers: Table::default(),
            messages: Table::default(),
            algorithms: Table::default(),
            streams: Table::default(),
            services: Table::default(),
            aliases: HashMap::new(),
            hooks: HashMap::new(),
            hook_order: Vec::new(),
            shaped: HashSet::new(),
            in_place: HashMap::new(),
            by_name: HashMap::new(),
            by_external: HashMap::new(),
            first_external: HashMap::new(),
            mcs: Table::default(),
            blocks: Table::default(),
            mc_refs: Table::default(),
            mc_imports: HashMap::new(),
            param_set_refs: Vec::new(),
            param_imports: HashMap::new(),
            block_clashes: Vec::new(),
            warnings: Vec::new(),
            invalid: Vec::new(),
            mc_containers: HashMap::new(),
            space_systems: HashSet::new(),
            system_aliases: Vec::new(),
            given_names: Vec::new(),
            tc_containers: Table::default(),
            vtypes: HashMap::new(),
            unencoded: HashMap::new(),
            value_only: false,
            value_room: None,
            session_room: HashMap::new(),
            value_dynamic: false,
            unbounded_value: false,
            room_used: false,
            room_types: HashSet::new(),
            history_depth: u32::MAX,
            ids: 0,
            aggregating: HashSet::new(),
            checking: false,
            unlaid: false,
            unused_refusals: Vec::new(),
            reached: HashMap::new(),
            layout_refused: HashSet::new(),
            sources,
            node_at: HashMap::new(),
            nodes: Table::default(),
            order: Vec::new(),
            segmented: HashSet::new(),
            container_segments: Vec::new(),
            ctypes: HashMap::new(),
            copy_origins: HashMap::new(),
            included_checks: Vec::new(),
            tc_conditional: false,
            received: false,
            packet_values: Vec::new(),
            seg_marks: HashMap::new(),
            recs: crate::model::Records::default(),
            node_edc: HashMap::new(),
            ahead: HashSet::new(),
            tc_family: false,
            restricting: false,
            condition: None,
            table: false,
            table_node: None,
            table_reads: Vec::new(),
            later_args: HashMap::new(),
            unplaced: Vec::new(),
            args_placed: HashSet::new(),
            placed_by_node: HashMap::new(),
            chosen: HashSet::new(),
            claims: HashMap::new(),
            derived: None,
            candidates: None,
            node_included: HashMap::new(),
            idle: HashSet::new(),
            node_assign: HashMap::new(),
            part_assignments: HashSet::new(),
            node_pos: HashMap::new(),
            fitted: HashMap::new(),
        };
        // Each root's name -> the place of its document.
        let mut seen: HashMap<&str, usize> = HashMap::new();
        for (i, root) in c.roots.clone().into_iter().enumerate() {
            if let Some(&first) = seen.get(root.name.as_str()) {
                let at = |d: usize| (Some(d), c.roots[d].at);
                return Err(c.duplicate(
                    at(first),
                    at(i),
                    &format!(
                        "two documents have the root SpaceSystem {}",
                        repr(&root.name)
                    ),
                ));
            }
            seen.insert(&root.name, i);
            c.index(root, &[])?;
        }
        let tm: Vec<(Key, (Key, &'a x::SequenceContainerType))> = c
            .containers
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        for (k, (p, sc)) in tm {
            c.tc_containers.set_default(k, (p, sc));
        }
        Ok(c)
    }

    /// Refuses, under `--resolve-open name-characters:reject`, the first
    /// name indexing found with a character the schema allows but the
    /// specification's text doesn't (contradictory 32), saying where it
    /// is. A name is part of every packet's interface, so
    /// `skip_unsupported` doesn't skip it.
    ///
    /// # Errors
    ///
    /// Unsupported, for such a name.
    pub(crate) fn refuse_name_characters(&self) -> Result<()> {
        for g in &self.given_names {
            check_name_characters(&self.resolve, &g.name, &g.where_)
                .map_err(|e| self.locate(e, &g.key, g.at))?;
        }
        Ok(())
    }

    /// Refuses AncillaryData kept for tcs-xtce in any SpaceSystem, on it
    /// or on what it holds that isn't an item compiled on its own (types,
    /// parameters, meta-commands, containers, streams and messages, which
    /// refuse their own as they are compiled), such as an algorithm, a
    /// service or a MessageSet, saying where the SpaceSystem is. It would
    /// change every packet, or packets that can't be told, so
    /// `skip_unsupported` doesn't skip it.
    ///
    /// # Errors
    ///
    /// Unsupported, if a SpaceSystem holds such AncillaryData.
    pub(crate) fn refuse_space_systems(&self) -> Result<()> {
        for root in &self.roots {
            let found = own_ancillary(
                &|w| root.write_xml(w, "SpaceSystem"),
                &ITEM_SETS,
                &format!(
                    "SpaceSystem {}",
                    qname(std::slice::from_ref(&root.name))
                ),
            )?;
            let Some(d) = found else {
                continue;
            };
            // Where the SpaceSystem that holds it starts.
            let mut ss = *root;
            for n in &d.space_system[1..] {
                if let Some(sub) = ss.space_system.iter().find(|s| s.name == *n)
                {
                    ss = sub;
                }
            }
            // Listed as compile lists what it can't compile.
            return Err(Error::Unsupported(Reason::list(
                UNSUPPORTED_HEADING,
                vec![Issue::at(
                    self.place(&d.space_system, ss.at),
                    format!(
                        "SpaceSystem {}: {}",
                        qname(&d.space_system),
                        own_ancillary_text(&d.name, &d.within)
                    ),
                )],
            )));
        }
        Ok(())
    }

    /// Finds the document a definition is in.
    ///
    /// # Arguments
    ///
    /// * `key` - The definition's key, whose first name is its document's
    ///           root SpaceSystem.
    ///
    /// # Returns
    ///
    /// The document's place in `roots`, if the key names one.
    pub(crate) fn doc_of(&self, key: &[String]) -> Option<usize> {
        self.roots
            .iter()
            .position(|r| key.first().is_some_and(|k| *k == r.name))
    }

    /// Refuses documents with elements outside XTCE 1.3's namespace,
    /// unless `--match-implementation element-namespace:yamcs` reads them
    /// by their names alone.
    ///
    /// # Errors
    ///
    /// Invalid, naming the first such element of each document.
    pub(crate) fn check_namespaces(&self) -> Result<()> {
        if self.resolve.departs("element-namespace").is_some() {
            return Ok(());
        }
        let found: Vec<Issue> = self
            .sources
            .iter()
            .enumerate()
            .filter_map(|(i, s)| {
                let f = s.foreign.as_ref()?;
                Some(Issue::at(
                    Some(s.location(i, f.offset)),
                    f.marked_message(),
                ))
            })
            .collect();
        if found.is_empty() {
            Ok(())
        } else {
            Err(issues_found(&found))
        }
    }

    /// Says where an element is: its document, and the line and column
    /// of its start tag, as the XML reader's errors give them.
    ///
    /// # Arguments
    ///
    /// * `doc` - The document's place in `roots`.
    /// * `at`  - Where the element starts.
    ///
    /// # Returns
    ///
    /// The place, or nothing when it isn't known.
    pub(crate) fn spot(&self, doc: Option<usize>, at: Pos) -> Option<Location> {
        let doc = doc?;
        let src = self.sources.get(doc)?;
        Some(src.location(doc, at.offset()?))
    }

    /// Says where a definition is, for an issue about it.
    ///
    /// # Arguments
    ///
    /// * `key` - The definition's key, whose first name is its document's
    ///           root SpaceSystem.
    /// * `at`  - Where its element starts.
    ///
    /// # Returns
    ///
    /// The place, or nothing when it isn't known.
    pub(crate) fn place(&self, key: &[String], at: Pos) -> Option<Location> {
        self.spot(self.doc_of(key), at)
    }

    /// Makes the issue of a name given twice where XTCE allows it once,
    /// saying where the second is and, after the message, where the
    /// first is, so that both can be found.
    ///
    /// # Arguments
    ///
    /// * `first`   - The document and position of the first element.
    /// * `second`  - The document and position of the second.
    /// * `message` - What the issue is.
    ///
    /// # Returns
    ///
    /// The error.
    pub(crate) fn duplicate(
        &self,
        first: (Option<usize>, Pos),
        second: (Option<usize>, Pos),
        message: &str,
    ) -> Error {
        let other = self
            .spot(first.0, first.1)
            .map_or_else(String::new, |s| format!(" (the other at {s})"));
        Error::Invalid(
            Issue::at(
                self.spot(second.0, second.1),
                format!("{message}{other}"),
            )
            .into(),
        )
    }

    /// Notes why a node failed: an issue goes on `invalid`, saying
    /// where the definition is, which [`Compiler::set_node_place`]
    /// recorded.
    ///
    /// # Arguments
    ///
    /// * `node` - The node.
    /// * `e`    - Why it failed.
    ///
    /// # Returns
    ///
    /// What the error says, for the node's `error`.
    ///
    /// # Errors
    ///
    /// A Cycle, as it was.
    pub(crate) fn node_failed(
        &mut self,
        node: &Shared<crate::model::Node>,
        e: Error,
    ) -> Result<String> {
        match e {
            Error::Invalid(m) => {
                let place = self.node_place(node);
                let text = m.marked();
                self.invalid.extend(
                    m.into_issues()
                        .into_iter()
                        .map(|i| i.located(place.clone())),
                );
                Ok(text)
            }
            e => self.caught(e).map(|r| r.marked()),
        }
    }

    /// Puts where a definition is before what an error says.
    ///
    /// # Arguments
    ///
    /// * `e`   - The error.
    /// * `key` - The definition's key.
    /// * `at`  - Where its element starts.
    ///
    /// # Returns
    ///
    /// The error, saying where; a Cycle as it was.
    pub(crate) fn locate(&self, e: Error, key: &[String], at: Pos) -> Error {
        let place = self.place(key, at);
        match e {
            e @ Error::Cycle(_) => e,
            e => e.map_reason(|r| r.located(place)),
        }
    }

    /// Makes the error of a loop in the documents, saying where the
    /// definition it was found at is.
    ///
    /// # Arguments
    ///
    /// * `key`     - The definition's key.
    /// * `at`      - Where its element starts.
    /// * `message` - What the loop is.
    ///
    /// # Returns
    ///
    /// The Cycle.
    pub(crate) fn cycle(
        &self,
        key: &[String],
        at: Pos,
        message: &str,
    ) -> Error {
        Error::Cycle(Issue::at(self.place(key, at), message).into())
    }

    /// Records where the definition of a node is, for what is said of it.
    ///
    /// # Arguments
    ///
    /// * `node` - The node.
    /// * `key`  - The key of its definition.
    /// * `at`   - Where the definition's element starts.
    pub(crate) fn set_node_place(
        &mut self,
        node: &Shared<crate::model::Node>,
        key: &[String],
        at: Pos,
    ) {
        self.node_at.insert(node.index(), (self.doc_of(key), at));
    }

    /// Says where the definition of a node is, as [`Compiler::place`]
    /// does.
    ///
    /// # Arguments
    ///
    /// * `node` - The node.
    ///
    /// # Returns
    ///
    /// The place, or nothing when it isn't known.
    pub(crate) fn node_place(
        &self,
        node: &Shared<crate::model::Node>,
    ) -> Option<Location> {
        let &(doc, at) = self.node_at.get(&node.index())?;
        self.spot(doc, at)
    }

    /// Says where the definition of each node is, as messages begin with
    /// it, for what the run-time codec says of a node.
    ///
    /// # Returns
    ///
    /// The text, `NAME: LINE:COLUMN: `, by the node's index; none for a
    /// node whose place isn't known.
    pub(crate) fn node_places(&self) -> HashMap<usize, String> {
        self.node_at
            .iter()
            .filter_map(|(&n, &(doc, at))| {
                Some((n, format!("{}: ", self.spot(doc, at)?)))
            })
            .collect()
    }

    /// Sorts out an error caught where something the documents name is
    /// compiled: an issue goes on `invalid`, which `compile` refuses
    /// whatever `skip_unsupported` says, and a loop goes on up.
    ///
    /// # Arguments
    ///
    /// * `e` - The error.
    ///
    /// # Returns
    ///
    /// What an issue or something unsupported says, with where each is,
    /// for what has it.
    ///
    /// # Errors
    ///
    /// Cycle, for a loop.
    pub(crate) fn caught(&mut self, e: Error) -> Result<Reason> {
        match e {
            Error::Unsupported(m) => Ok(m),
            Error::Invalid(m) => {
                self.invalid.extend(m.issues().iter().cloned());
                Ok(m)
            }
            e => Err(e),
        }
    }

    /// Records the definitions of a SpaceSystem and those within it in the
    /// parser's tables, by key.
    ///
    /// # Arguments
    ///
    /// * `ss`     - The SpaceSystem.
    /// * `parent` - The key of the SpaceSystem that holds it; empty for a
    ///              document's root.
    ///
    /// # Errors
    ///
    /// Invalid, if two definitions that XTCE's keys say must have
    /// different names have the same one.
    fn index(
        &mut self,
        ss: &'a x::SpaceSystemType,
        parent: &[String],
    ) -> Result<()> {
        let path = child(parent, &ss.name);
        let where_ = format!("SpaceSystem {}", qname(&path));
        check_name(&ss.name, &where_)
            .map_err(|e| self.locate(e, &path, ss.at))?;
        self.given_names.push(GivenName {
            name: ss.name.clone(),
            where_,
            key: path.clone(),
            at: ss.at,
        });
        self.space_systems.insert(path.clone());
        for a in ss.alias_set.iter().flat_map(|s| s.alias.iter()) {
            self.system_aliases.push((
                path.clone(),
                a.name_space.clone(),
                a.alias.clone(),
            ));
        }
        // The names each of XTCE's keys has seen in this SpaceSystem.
        let mut names = Names::default();
        if let Some(sset) = &ss.service_set {
            for sv in &sset.service {
                let key =
                    names.unique(self, &path, "services", &sv.name, sv.at)?;
                self.alias(&key, sv.alias_set.as_ref());
                self.services.insert(key, (path.clone(), sv));
            }
        }
        let tm = ss.telemetry_meta_data.as_ref();
        let tc = ss.command_meta_data.as_ref();
        // Each holds parameter types, parameters, algorithms and streams,
        // and whether it is telemetry's.
        type Md<'b> = (
            Option<&'b x::ParameterTypeSetType>,
            Option<&'b x::ParameterSetType>,
            Option<&'b x::AlgorithmSetType>,
            Option<&'b x::StreamSetType>,
            bool,
        );
        let mds: Vec<Md<'a>> = [
            tm.map(|m| {
                (
                    m.parameter_type_set.as_ref(),
                    m.parameter_set.as_ref(),
                    m.algorithm_set.as_ref(),
                    m.stream_set.as_ref(),
                    true,
                )
            }),
            tc.map(|m| {
                (
                    m.parameter_type_set.as_ref(),
                    m.parameter_set.as_ref(),
                    m.algorithm_set.as_ref(),
                    m.stream_set.as_ref(),
                    false,
                )
            }),
        ]
        .into_iter()
        .flatten()
        .collect();
        for (pts, ps, als, sts, is_tm) in mds {
            if let Some(als) = als {
                for ch in &als.items {
                    let name = match ch {
                        x::AlgorithmSetChoice::CustomAlgorithm(a) => &a.name,
                        x::AlgorithmSetChoice::MathAlgorithm(a) => &a.name,
                    };
                    let at = mission::algorithm_at(ch);
                    let key =
                        names.unique(self, &path, "algorithms", name, at)?;
                    self.alias(
                        &key,
                        match ch {
                            x::AlgorithmSetChoice::CustomAlgorithm(a) => {
                                a.alias_set.as_ref()
                            }
                            x::AlgorithmSetChoice::MathAlgorithm(a) => {
                                a.alias_set.as_ref()
                            }
                        },
                    );
                    self.algorithms.insert(key, (path.clone(), ch));
                }
            }
            if let Some(pts) = pts {
                for ch in &pts.items {
                    let t = XType::P(Box::new(ch.clone()));
                    let key = names.unique(
                        self,
                        &path,
                        "parameter types",
                        t.name(),
                        t.at(),
                    )?;
                    self.alias(&key, t.aliases());
                    if !is_tm {
                        self.command_ptypes.insert(key.clone());
                    }
                    self.ptypes.insert(key, (path.clone(), t));
                }
            }
            if let Some(ps) = ps {
                for ch in &ps.items {
                    match ch {
                        x::ParameterSetChoice::Parameter(p) => {
                            let key = names.unique(
                                self,
                                &path,
                                "parameters",
                                &p.name,
                                p.at,
                            )?;
                            self.alias(&key, p.alias_set.as_ref());
                            self.params.insert(key, (path.clone(), p));
                        }
                        // Read once the resolutions are known, by
                        // `import_parameters` (undefined 69).
                        x::ParameterSetChoice::ParameterRef(r) => {
                            self.param_set_refs.push((path.clone(), r));
                        }
                    }
                }
            }
            if let Some(sts) = sts {
                for ch in &sts.items {
                    let name = match ch {
                        x::StreamSetChoice::FixedFrameStream(s) => &s.name,
                        x::StreamSetChoice::VariableFrameStream(s) => &s.name,
                        x::StreamSetChoice::CustomStream(s) => &s.name,
                    };
                    let at = mission::stream_at(ch);
                    let key = names.unique(self, &path, "streams", name, at)?;
                    self.alias(
                        &key,
                        match ch {
                            x::StreamSetChoice::FixedFrameStream(s) => {
                                s.alias_set.as_ref()
                            }
                            x::StreamSetChoice::VariableFrameStream(s) => {
                                s.alias_set.as_ref()
                            }
                            x::StreamSetChoice::CustomStream(s) => {
                                s.alias_set.as_ref()
                            }
                        },
                    );
                    if is_tm {
                        self.streams.insert(key, (path.clone(), ch));
                    }
                }
            }
        }
        if let Some(tm) = tm {
            if let Some(ms) = &tm.message_set {
                for m in &ms.message {
                    let key =
                        names.unique(self, &path, "messages", &m.name, m.at)?;
                    self.alias(&key, m.alias_set.as_ref());
                    self.messages.insert(key, (path.clone(), m));
                }
            }
            if let Some(cs) = &tm.container_set {
                for sc in &cs.sequence_container {
                    let key = names.unique(
                        self,
                        &path,
                        "containers",
                        &sc.name,
                        sc.at,
                    )?;
                    self.alias(&key, sc.alias_set.as_ref());
                    self.containers.insert(key, (path.clone(), sc));
                }
            }
        }
        if let Some(tc) = tc {
            if let Some(ats) = &tc.argument_type_set {
                for ch in &ats.items {
                    let t = XType::A(Box::new(ch.clone()));
                    let key = names.unique(
                        self,
                        &path,
                        "argument types",
                        t.name(),
                        t.at(),
                    )?;
                    self.alias(&key, t.aliases());
                    self.atypes.insert(key, (path.clone(), t));
                }
            }
            if let Some(ccs) = &tc.command_container_set {
                for c in &ccs.command_container {
                    let key = names.unique(
                        self,
                        &path,
                        "containers",
                        &c.name,
                        c.at,
                    )?;
                    self.alias(&key, c.alias_set.as_ref());
                    self.tc_containers.insert(key, (path.clone(), c));
                }
            }
            if let Some(mcs) = &tc.meta_command_set {
                for ch in &mcs.items {
                    let mc = match ch {
                        x::MetaCommandSetChoice::MetaCommand(mc) => mc,
                        x::MetaCommandSetChoice::BlockMetaCommand(b) => {
                            let key = names.unique(
                                self,
                                &path,
                                "block meta-commands",
                                &b.name,
                                b.at,
                            )?;
                            self.alias(&key, b.alias_set.as_ref());
                            self.blocks.insert(key, (path.clone(), b));
                            continue;
                        }
                        x::MetaCommandSetChoice::MetaCommandRef(r) => {
                            // The SpaceSystem "acts as if the MetaCommand
                            // being referenced is in the MetaCommandSet"
                            // (660.1-G-2, 4.4.5.4.2): it gives the
                            // meta-command its own name there too.
                            let name = r.trim().rsplit('/').next().unwrap();
                            let key = names.unique(
                                self,
                                &path,
                                "meta-commands",
                                name,
                                mcs.at,
                            )?;
                            self.mc_refs.insert(
                                key,
                                (path.clone(), r.as_str(), mcs.at),
                            );
                            continue;
                        }
                    };
                    let key = names.unique(
                        self,
                        &path,
                        "meta-commands",
                        &mc.name,
                        mc.at,
                    )?;
                    // Each argument's name -> where its element starts.
                    let mut seen: HashMap<&str, Pos> = HashMap::new();
                    let where_ = format!("meta-command {}", qname(&key));
                    for a in
                        mc.argument_list.iter().flat_map(|l| l.argument.iter())
                    {
                        check_name(&a.name, &where_)
                            .map_err(|e| self.locate(e, &key, a.at))?;
                        self.given_names.push(GivenName {
                            name: a.name.clone(),
                            where_: where_.clone(),
                            key: key.clone(),
                            at: a.at,
                        });
                        if let Some(&first) = seen.get(a.name.as_str()) {
                            let doc = self.doc_of(&key);
                            return Err(self.duplicate(
                                (doc, first),
                                (doc, a.at),
                                &format!(
                                    "{where_}: two arguments are named {}",
                                    repr(&a.name)
                                ),
                            ));
                        }
                        seen.insert(&a.name, a.at);
                    }
                    self.alias(&key, mc.alias_set.as_ref());
                    self.mcs.insert(key.clone(), (path.clone(), mc));
                    // The Element Description (3.3.2) puts it in the
                    // namespace of the ContainerSet and the
                    // CommandContainerSet.
                    if let Some(cc) = &mc.command_container {
                        let ckey = names.unique(
                            self,
                            &path,
                            "containers",
                            &cc.name,
                            cc.at,
                        )?;
                        self.alias(&ckey, cc.alias_set.as_ref());
                        self.mc_containers.insert(ckey, key);
                    }
                }
                self.shared_block_names(&names, &path, mcs);
            }
        }
        self.given_names.append(&mut names.given);
        for sub in &ss.space_system {
            self.index(sub, &path)?;
        }
        Ok(())
    }

    /// Notes each BlockMetaCommand that has the name of a meta-command in
    /// its SpaceSystem, its own or one a MetaCommandRef gives, in
    /// `block_clashes` (ambiguous 19).
    ///
    /// # Arguments
    ///
    /// * `names` - The names given in the SpaceSystem.
    /// * `path`  - The SpaceSystem's key.
    /// * `mcs`   - Its MetaCommandSet.
    fn shared_block_names(
        &mut self,
        names: &Names,
        path: &[String],
        mcs: &x::MetaCommandSetType,
    ) {
        let Some(commands) = names.seen.get("meta-commands") else {
            return;
        };
        for ch in &mcs.items {
            if let x::MetaCommandSetChoice::BlockMetaCommand(b) = ch {
                if commands.contains_key(&b.name) {
                    self.block_clashes.push((child(path, &b.name), b.at));
                }
            }
        }
    }

    /// Refuses a BlockMetaCommand that has the name of a meta-command in
    /// its SpaceSystem, unless `--resolve-open block-names:separate` keeps
    /// their names apart (ambiguous 19).
    ///
    /// # Errors
    ///
    /// Unsupported, naming the option, for the first block that does.
    pub(super) fn refuse_block_clashes(&self) -> Result<()> {
        if self.resolve.is("block-names", "separate") {
            return Ok(());
        }
        let Some((key, at)) = self.block_clashes.first() else {
            return Ok(());
        };
        let path = &key[..key.len() - 1];
        crate::resolve::rejected(
            "block-names",
            &format!("SpaceSystem {}", qname(path)),
            &format!(
                "a BlockMetaCommand and a meta-command are both named {}, \
                 which XTCE may forbid (ambiguous 19)",
                repr(key.last().unwrap())
            ),
        )
        .map_err(|e| self.locate(e, key, *at))
    }

    /// Follows each MetaCommandRef to the meta-command it imports, through
    /// any chain of them, into `mc_imports`.
    ///
    /// # Errors
    ///
    /// Cycle, naming each link, if a chain of them is a loop;
    /// Unsupported, if one names nothing, or names a BlockMetaCommand
    /// without `skip_unsupported`, which leaves that one out with a
    /// warning.
    pub(super) fn import_commands(&mut self) -> Result<()> {
        for key in self.mc_refs.keys().to_vec() {
            let has = |k: &[String]| {
                self.mcs.contains(k)
                    || self.mc_refs.contains(k)
                    || self.blocks.contains(k)
            };
            let (last, next) = self.follow_refs(
                &self.mc_refs,
                &key,
                &has,
                "meta-command",
                "MetaCommandRef",
            )?;
            if self.mcs.contains(&next) {
                self.mc_imports.insert(key, next);
                continue;
            }
            let (path, r, at) = self.mc_refs.get(&last).unwrap().clone();
            let m = Issue::at(
                self.place(&last, at),
                format!(
                    "the MetaCommandRef {} in SpaceSystem {} names the \
                     BlockMetaCommand {}: importing a block is not \
                     implemented",
                    repr(r),
                    qname(&path),
                    qname(&next)
                ),
            );
            if !self.skip_unsupported {
                return Err(Error::Unsupported(m.into()));
            }
            self.warn(format!("{}; it is left out", m.marked()));
        }
        Ok(())
    }

    /// Follows a chain of references, each the name another gives, from
    /// one to the first name that isn't another reference of the chain.
    ///
    /// # Arguments
    ///
    /// * `refs`    - The references, by the key each gives a name: its
    ///               SpaceSystem's key, the reference as written, and
    ///               where it is.
    /// * `start`   - The key of the first reference.
    /// * `has`     - Says whether a key names one of what they name, or
    ///               another reference.
    /// * `what`    - What they name, for error messages.
    /// * `element` - The references' element, for error messages.
    ///
    /// # Returns
    ///
    /// The key of the last reference of the chain, and of what it names.
    ///
    /// # Errors
    ///
    /// Cycle, naming each link, if the chain is a loop, at the reference
    /// that closes it; as [`Compiler::resolve`], if one names nothing.
    fn follow_refs(
        &self,
        refs: &Table<(Key, &'a str, Pos)>,
        start: &Key,
        has: &dyn Fn(&[String]) -> bool,
        what: &str,
        element: &str,
    ) -> Result<(Key, Key)> {
        let mut chain = vec![start.clone()];
        loop {
            let cur = chain.last().unwrap();
            let (path, r, at) = refs.get(cur).unwrap().clone();
            let next = self
                .resolve(r, &path, has, what)
                .map_err(|e| self.locate(e, &path, at))?;
            if !refs.contains(&next) {
                return Ok((cur.clone(), next));
            }
            if chain.contains(&next) {
                chain.push(next);
                let links: Vec<String> =
                    chain.iter().map(|k| qname(k)).collect();
                return Err(self.cycle(
                    &path,
                    at,
                    &format!("{element} loop: {}", links.join(" names ")),
                ));
            }
            chain.push(next);
        }
    }

    /// Reads each ParameterRef of a ParameterSet, which XTCE says
    /// includes "a Parameter defined in another sub-system in this
    /// sub-system" (XTCE 1.3 schema, line 5505) without saying how a name finds
    /// it there (undefined 69). Under `--resolve-open
    /// parameter-set-ref:also-here` it gives the parameter it names its own
    /// name in the ParameterRef's SpaceSystem too, in `param_imports`, so that
    /// a reference finds it there as it would one declared there; the parameter
    /// stays one parameter, compiled where it is defined. Under `ignore` it has
    /// no effect on names, its reference only having to name a parameter. Under
    /// `reject`, the default, the names are recorded as under `also-here`, and
    /// a name that would find a parameter only by way of one is refused, here
    /// or in [`Compiler::resolve_param`], as are what `also-here` alone
    /// refuses.
    ///
    /// # Errors
    ///
    /// Under `also-here`: Invalid, for a name that is no XTCE name, a
    /// name a parameter declared in the SpaceSystem or another
    /// ParameterRef there has already, or a reference that names no
    /// parameter; Unsupported, for a reference through an alias's
    /// namespace, which gives no name until it is resolved; Cycle, naming
    /// each link, if ParameterRefs naming each other loop. Under
    /// `reject`, the same, but Unsupported, naming the flag, for a name
    /// already had and for a reference found by way of another
    /// ParameterRef, which `ignore` reads otherwise. Under `ignore`,
    /// Invalid for a reference that names no parameter.
    pub(super) fn import_parameters(&mut self) -> Result<()> {
        let refs = self.param_set_refs.clone();
        let place = |path: &Key, r: &x::ParameterRefType| {
            format!(
                "ParameterRef {} in SpaceSystem {}",
                repr(&r.parameter_ref),
                qname(path)
            )
        };
        let reject = self.resolve.is("parameter-set-ref", "reject");
        if self.resolve.is("parameter-set-ref", "ignore") {
            for (path, r) in &refs {
                self.resolve_param(&r.parameter_ref, path)
                    .map_err(|e| self.locate(e, path, r.at))?;
            }
            return Ok(());
        }
        // The name each gives -> its SpaceSystem, reference and place.
        let mut named: Table<(Key, &'a str, Pos)> = Table::default();
        for (path, r) in &refs {
            let where_ = place(path, r);
            let name = r.parameter_ref.trim().rsplit('/').next().unwrap_or("");
            if name.contains(':') {
                return unsupported(format!(
                    "{where_}: it names the parameter through an alias's \
                     namespace, but the parameter is included under its own \
                     name, which isn't known until the reference is \
                     resolved: name the parameter by its name"
                ))
                .map_err(|e| self.locate(e, path, r.at));
            }
            check_name(name, &where_)
                .and_then(|()| {
                    check_name_characters(&self.resolve, name, &where_)
                })
                .map_err(|e| self.locate(e, path, r.at))?;
            let key = child(path, name);
            let first = match (self.params.get(&key), named.get(&key)) {
                (Some((_, p)), _) => {
                    Some((p.at, "a parameter of that name is declared"))
                }
                (None, Some((_, _, at))) => Some((
                    *at,
                    "another ParameterRef includes one of that name",
                )),
                (None, None) => None,
            };
            if let Some((at, what)) = first {
                if reject {
                    return crate::resolve::rejected(
                        "parameter-set-ref",
                        &where_,
                        &format!(
                            "it would include a parameter named {} in \
                             SpaceSystem {}, where {what}; XTCE doesn't say \
                             whether a ParameterRef gives the parameter a \
                             name there (undefined 69), and one reading \
                             finds the names clash while another gives the \
                             ParameterRef no effect on names",
                            repr(name),
                            qname(path)
                        ),
                    )
                    .map_err(|e| self.locate(e, path, r.at));
                }
                let doc = self.doc_of(path);
                return Err(self.duplicate(
                    (doc, at),
                    (doc, r.at),
                    &format!(
                        "{where_}: it includes a parameter named {} in \
                         SpaceSystem {}, where {what}: rename one of them, \
                         or leave out the ParameterRef",
                        repr(name),
                        qname(path)
                    ),
                ));
            }
            named.insert(key, (path.clone(), r.parameter_ref.as_str(), r.at));
        }
        let has = |k: &[String]| self.params.contains(k) || named.contains(k);
        if reject {
            // A ParameterRef whose own reference finds what another
            // ParameterRef includes finds it only by way of that one.
            for (path, r, at) in named.iter().map(|(_, v)| v) {
                let found = self
                    .resolve(r, path, &has, "parameter")
                    .map_err(|e| self.locate(e, path, *at))?;
                if named.contains(&found) {
                    let (by, _, _) = named.get(&found).unwrap();
                    return crate::resolve::rejected(
                        "parameter-set-ref",
                        &format!(
                            "ParameterRef {} in SpaceSystem {}",
                            repr(r),
                            qname(path)
                        ),
                        &format!(
                            "it names {}, which is a parameter only by way \
                             of the ParameterRef in SpaceSystem {}; XTCE \
                             doesn't say whether a ParameterRef gives a \
                             parameter a name there (undefined 69): name \
                             the parameter by its own path instead",
                            qname(&found),
                            qname(by)
                        ),
                    )
                    .map_err(|e| self.locate(e, path, *at));
                }
            }
        }
        let mut imports = Vec::new();
        for key in named.keys() {
            let (_, target) = self.follow_refs(
                &named,
                key,
                &has,
                "parameter",
                "ParameterRef",
            )?;
            imports.push((key.clone(), target));
        }
        for (key, target) in imports {
            self.param_imports.insert(key, target);
        }
        Ok(())
    }

    /// Records the aliases an item has, under the SpaceSystem it is in.
    ///
    /// # Arguments
    ///
    /// * `key` - The item's key.
    /// * `set` - Its AliasSet, if it has one.
    fn alias(&mut self, key: &Key, set: Option<&x::AliasSetType>) {
        let parent = key[..key.len() - 1].to_vec();
        for a in set.iter().flat_map(|s| s.alias.iter()) {
            self.aliases
                .entry((parent.clone(), a.name_space.clone(), a.alias.clone()))
                .or_default()
                .push(key.clone());
        }
    }

    /// Says whether a relative path that doesn't start with `.` or `..`
    /// is looked for from each SpaceSystem enclosing the one it is in, as
    /// `--resolve-open path-scope:upward` says, and as `path-scope:reject`
    /// does to find what only that search finds (undefined 91).
    ///
    /// # Returns
    ///
    /// Whether it is.
    fn upward_paths(&self) -> bool {
        !self.resolve.is("path-scope", "exact")
    }

    /// Resolves an XTCE name reference relative to a SpaceSystem.
    ///
    /// Absolute paths start with `/`, and then the name of a document's
    /// root or of a SpaceSystem within the root of `cur`'s tree, as
    /// `--resolve-open absolute-path` says (undefined 101). Relative paths
    /// may use `.` and `..`. An unqualified name is looked
    /// up from `cur` and then from each enclosing SpaceSystem, as
    /// `--resolve-open name-scope` says (contradictory 29); a relative path
    /// that doesn't start with `.` or `..` is too, as `--resolve-open
    /// path-scope` says (undefined 91).
    ///
    /// # Arguments
    ///
    /// * `ref_` - The reference.
    /// * `cur`  - The key of the SpaceSystem it is written in.
    /// * `has`  - Says whether a key names one of what it names.
    /// * `what` - What it names, for error messages.
    ///
    /// # Returns
    ///
    /// The key of the definition it names.
    ///
    /// # Errors
    ///
    /// Unsupported, if it names nothing.
    pub(crate) fn resolve(
        &self,
        ref_: &str,
        cur: &[String],
        has: &dyn Fn(&[String]) -> bool,
        what: &str,
    ) -> Result<Key> {
        let r = ref_.trim();
        let upward_names = self.resolve.is("name-scope", "upward");
        // XTCE 1.3 reserves ':' for separating names from aliases by
        // their namespaces; the Element Description says no reference
        // names an alias (contradictory 70).
        let aliased = self.resolve.is("alias-refs", "namespace");
        let reject = self.resolve.is("name-scope", "reject");
        let unqualified = !r.contains('/');
        // What a key names: itself, if it names one, or else the one an
        // alias it ends in names.  An alias found only in an enclosing
        // SpaceSystem is refused as a name is (contradictory 29, undefined
        // 91), which scoped does for either.
        let found = |key: &Key| -> Option<Result<Key>> {
            if has(key) {
                return Some(Ok(key.clone()));
            }
            let (last, parent) = key.split_last()?;
            let (ns, alias) = last.rsplit_once(':').filter(|_| aliased)?;
            let found: Vec<&Key> = self
                .aliases
                .get(&(parent.to_vec(), ns.to_string(), alias.to_string()))
                .into_iter()
                .flatten()
                .filter(|k| has(k))
                .collect();
            match found[..] {
                [] => None,
                [k] => Some(Ok(k.clone())),
                _ => Some(invalid(format!(
                    "{what} reference {} in {} names {} through alias {} of \
                     namespace {}: name one of them",
                    repr(r),
                    qname(cur),
                    found
                        .iter()
                        .map(|k| qname(k))
                        .collect::<Vec<_>>()
                        .join(" and "),
                    repr(alias),
                    repr(ns)
                ))),
            }
        };
        let name_scope = self.resolve.get("name-scope");
        let path_scope = self.resolve.get("path-scope");
        let absolute = self.resolve.get("absolute-path");
        if let Some(own) = self.own_first_step(r, cur) {
            // A relative path whose first step names no SpaceSystem in
            // the one it is written in, but is that SpaceSystem's own
            // name (undefined 86): under includes-self that SpaceSystem
            // counts itself, after its own items, so the path is taken
            // from it without its first step. From a SpaceSystem that
            // encloses it, the same path names the same key, so only the
            // one it is written in needs counting.
            let first = &candidates_with(r, cur, false, false, absolute)[0];
            if found(first).is_none() {
                if let Some(key) = found(&own) {
                    let key = key?;
                    if self.resolve.is("self-name", "includes-self") {
                        return Ok(key);
                    }
                    // reject: refused unless the search without it finds
                    // the same, as path-scope:upward does from the
                    // SpaceSystem above.
                    if let Scoped::Found(Ok(k)) =
                        scoped(r, cur, name_scope, path_scope, absolute, &found)
                    {
                        if k == key {
                            return Ok(k);
                        }
                    }
                    return crate::resolve::rejected(
                        "self-name",
                        &format!(
                            "{what} reference {} in {}",
                            repr(r),
                            qname(cur)
                        ),
                        &format!(
                            "its first step {} names no SpaceSystem in {}, \
                             but {} is named so itself, and XTCE doesn't \
                             say whether a SpaceSystem is a node of the \
                             tree its references search (undefined 86): \
                             name it by its path, {}",
                            repr(cur.last().expect("a SpaceSystem's key")),
                            qname(cur),
                            qname(cur),
                            qname(&key)
                        ),
                    );
                }
            }
        }
        match scoped(r, cur, name_scope, path_scope, absolute, found) {
            Scoped::Found(k) => return k,
            Scoped::Refused { tag, tried, value } => {
                return crate::model::unsupported(scope_refusal(
                    tag, what, r, cur, &tried, &value?,
                ));
            }
            Scoped::Missing(_) => {}
        }
        if what == "SpaceSystem" && unqualified {
            // A SpaceSystem the search looks in may have the name itself;
            // XTCE doesn't say whether it is in the tree searched
            // (undefined 86). Only a root, or under name-scope:local the
            // SpaceSystem the reference is in, isn't found as a child of
            // the one above it, so only they are left to here.
            let top = if upward_names || reject {
                1
            } else {
                cur.len().max(1)
            };
            let own = (top..=cur.len()).rev().find(|&i| cur[i - 1] == r);
            // tcs-xtce 0 left the reference unresolved, an issue in the
            // document, and its pin does so still.
            let pinned = self.resolve.pinned("self-name") == Some(0);
            if let Some(i) = own.filter(|_| !pinned) {
                let key = cur[..i].to_vec();
                if self.resolve.is("self-name", "reject") {
                    return crate::resolve::rejected(
                        "self-name",
                        &format!(
                            "{what} reference {} in {}",
                            repr(r),
                            qname(cur)
                        ),
                        &format!(
                            "no SpaceSystem the search looks in has a \
                             SpaceSystem {} in it, but {} is named so \
                             itself, and XTCE doesn't say whether a \
                             SpaceSystem is a node of the tree its \
                             references search (undefined 86): name it \
                             by its path, {}",
                            repr(r),
                            qname(&key),
                            qname(&key)
                        ),
                    );
                }
                if reject && i < cur.len() {
                    return crate::model::unsupported(scope_refusal(
                        "name-scope",
                        what,
                        r,
                        cur,
                        &[],
                        &key,
                    ));
                }
                return Ok(key);
            }
        }
        self.refuse_system_alias_step(r, cur, upward_names || reject, what)?;
        let hint = if r.contains(':') && !aliased {
            "; XTCE names have no ':', which XTCE 1.3 reserves for naming \
             through an alias's namespace: give \x01--resolve-open \
             alias-refs:namespace to read it as namespace:alias"
        } else {
            ""
        };
        invalid(format!(
            "unresolved {what} reference {} in {}{hint}",
            repr(r),
            qname(cur)
        ))
    }

    /// Gives the key a relative path names with its first step taken as
    /// the SpaceSystem it is written in, where that step is that
    /// SpaceSystem's own name (undefined 86), unless `--resolve-open
    /// self-name` is pinned to tcs-xtce 0, which didn't read it so.
    ///
    /// # Arguments
    ///
    /// * `r`   - The reference, trimmed.
    /// * `cur` - The key of the SpaceSystem it is written in.
    ///
    /// # Returns
    ///
    /// The key of the rest of the path from `cur`, or `None` if `r` isn't
    /// a relative path of more than one step whose first is `cur`'s name.
    fn own_first_step(&self, r: &str, cur: &[String]) -> Option<Key> {
        let (first, rest) = r.split_once('/')?;
        let own = cur.last()?;
        if first != own
            || rest.is_empty()
            || self.resolve.pinned("self-name") == Some(0)
        {
            return None;
        }
        let absolute = self.resolve.get("absolute-path");
        candidates_with(rest, cur, false, false, absolute)
            .into_iter()
            .next()
    }

    /// Refuses a reference that names nothing, if a step of its path
    /// that should be a SpaceSystem names none but is the alias of one:
    /// XTCE gives SpaceSystems aliases without saying whether a path may
    /// use one as a step (undefined 70), so such a reference is refused as
    /// that issue rather than as naming nothing.
    ///
    /// # Arguments
    ///
    /// * `r`            - The reference, trimmed.
    /// * `cur`          - The key of the SpaceSystem it is written in.
    /// * `upward_names` - Whether an unqualified name is looked for in each
    ///                    enclosing SpaceSystem too, as in `resolve`.
    /// * `what`         - What it names, for error messages.
    ///
    /// # Errors
    ///
    /// Rejected, under `--resolve-open system-alias-path:reject`, for a
    /// step that is a SpaceSystem's alias; under `not-visible` the step
    /// is left to be unresolved.
    fn refuse_system_alias_step(
        &self,
        r: &str,
        cur: &[String],
        upward_names: bool,
        what: &str,
    ) -> Result<()> {
        // Under system-alias-path:not-visible an alias names nothing, as
        // the Green Book's note at 3.4.2.5 says, so the step is left to
        // be unresolved, an issue in the document.
        if self.system_aliases.is_empty()
            || self.resolve.is("system-alias-path", "not-visible")
        {
            return Ok(());
        }
        let upward_paths = self.upward_paths();
        let absolute = self.resolve.get("absolute-path");
        for key in candidates_with(r, cur, upward_names, upward_paths, absolute)
        {
            // The steps that should be SpaceSystems: all but the last,
            // and the last too where a SpaceSystem is what is named.
            let n = if what == "SpaceSystem" {
                key.len()
            } else {
                key.len().saturating_sub(1)
            };
            for j in 0..n {
                if self.space_systems.contains(&key[..=j]) {
                    continue;
                }
                let step = key[j].as_str();
                let Some((ss, ns, alias)) =
                    self.system_aliases.iter().find(|(ss, ns, alias)| {
                        ss[..ss.len() - 1] == key[..j]
                            && (alias == step
                                || format!("{ns}:{alias}") == step)
                    })
                else {
                    break;
                };
                return crate::resolve::rejected(
                    "system-alias-path",
                    &format!("{what} reference {} in {}", repr(r), qname(cur)),
                    &format!(
                        "its step {} names no SpaceSystem, but is the alias \
                         {} (nameSpace {}) of SpaceSystem {}, and XTCE \
                         doesn't say whether a reference path may use a \
                         SpaceSystem's alias as a step (undefined 70): name \
                         the SpaceSystem by its name, {}",
                        repr(step),
                        repr(alias),
                        repr(ns),
                        qname(ss),
                        repr(ss.last().expect("a SpaceSystem's name"))
                    ),
                );
            }
        }
        Ok(())
    }

    /// Resolves a reference to a type.
    ///
    /// # Arguments
    ///
    /// * `ref_`  - The reference.
    /// * `cur`   - The key of the SpaceSystem it is written in.
    /// * `table` - The table of types it names one of.
    /// * `what`  - What it names, for error messages.
    ///
    /// # Returns
    ///
    /// The type's key.
    ///
    /// # Errors
    ///
    /// Unsupported, if it names no type.
    pub(crate) fn resolve_type(
        &self,
        ref_: &str,
        cur: &[String],
        table: TypeTable,
        what: &str,
    ) -> Result<Key> {
        let t = self.types(table);
        self.resolve(ref_, cur, &|k| t.contains(k), what)
    }

    /// Gives a table of types.
    ///
    /// # Arguments
    ///
    /// * `table` - Which.
    ///
    /// # Returns
    ///
    /// The table.
    pub(crate) fn types(&self, table: TypeTable) -> &Table<(Key, XType)> {
        match table {
            TypeTable::Param => &self.ptypes,
            TypeTable::Arg => &self.atypes,
        }
    }

    /// Resolves a reference to a parameter, finding a parameter that a
    /// ParameterRef includes in a SpaceSystem as though it were declared
    /// there, as `--resolve-open parameter-set-ref:also-here` has it do;
    /// under `reject`, refusing one found so, as `ignore` would find
    /// another parameter or none (undefined 69).
    ///
    /// # Arguments
    ///
    /// * `ref_` - The reference, naming a whole parameter.
    /// * `cur`  - The key of the SpaceSystem it is written in.
    ///
    /// # Returns
    ///
    /// The key of the parameter, where it is declared.
    ///
    /// # Errors
    ///
    /// Invalid, if it names no parameter, or what [`Compiler::resolve`]
    /// refuses; Unsupported, under `parameter-set-ref:reject`, if it
    /// names a parameter only by way of a ParameterRef.
    pub(crate) fn resolve_param(
        &self,
        ref_: &str,
        cur: &[String],
    ) -> Result<Key> {
        let has = |k: &[String]| {
            self.params.contains(k) || self.param_imports.contains_key(k)
        };
        let key = self.resolve(ref_, cur, &has, "parameter")?;
        let Some(target) = self.param_imports.get(&key) else {
            return Ok(key);
        };
        if self.resolve.is("parameter-set-ref", "reject") {
            return crate::resolve::rejected(
                "parameter-set-ref",
                &format!(
                    "parameter reference {} in {}",
                    repr(ref_),
                    qname(cur)
                ),
                &format!(
                    "it finds {} only by way of the ParameterRef that \
                     includes it in SpaceSystem {}; XTCE doesn't say whether \
                     a ParameterRef gives a parameter a name there \
                     (undefined 69): name the parameter by its own path, {}",
                    qname(target),
                    qname(&key[..key.len() - 1]),
                    qname(target)
                ),
            );
        }
        Ok(target.clone())
    }

    /// Resolves a reference to a parameter, or to a member or element of
    /// one. A path that names no parameter but would name a member of one
    /// with `/` before its name, as Yamcs allows, is refused as a Yamcs
    /// extension.
    ///
    /// # Arguments
    ///
    /// * `ref_` - The reference.
    /// * `cur`  - The key of the SpaceSystem it is written in.
    ///
    /// # Returns
    ///
    /// The parameter's key and the member steps.
    ///
    /// # Errors
    ///
    /// Invalid, if it names no parameter; Unsupported, if it names a
    /// member after `/`.
    pub(crate) fn param_ref(
        &self,
        ref_: &str,
        cur: &[String],
    ) -> Result<(Key, Vec<crate::model::Step>)> {
        let (base, members) = types::member_path(ref_)?;
        match self.resolve_param(&base, cur) {
            Ok(k) => Ok((k, members)),
            Err(e) => {
                self.refuse_slash_member(ref_, cur)?;
                Err(e)
            }
        }
    }

    /// Refuses a parameter reference that names no parameter but would
    /// name a member of one with `/` before the member's name, such as
    /// `CCSDS_Packet_ID/Version`, as Yamcs reads it.
    ///
    /// # Arguments
    ///
    /// * `ref_` - The reference, which names no parameter.
    /// * `cur`  - The key of the SpaceSystem it is written in.
    ///
    /// # Errors
    ///
    /// Unsupported, if it is such a reference, naming the member as XTCE
    /// does.
    pub(crate) fn refuse_slash_member(
        &self,
        ref_: &str,
        cur: &[String],
    ) -> Result<()> {
        let (base, members) = types::member_path(ref_)?;
        if !members.is_empty() {
            return Ok(());
        }
        let parts: Vec<&str> = base.split('/').collect();
        for i in (1..parts.len()).rev() {
            let head = parts[..i].join("/");
            let steps = &parts[i..];
            if head.trim_matches('/').is_empty()
                || !steps.iter().all(|p| types::is_member_name(p))
            {
                continue;
            }
            if self.resolve_param(&head, cur).is_ok() {
                return unsupported(format!(
                    "parameter reference {} in {}, a member named after /, \
                     {YAMCS_EXTENSION}; name it as {}",
                    repr(ref_.trim()),
                    qname(cur),
                    repr(&format!("{head}.{}", steps.join(".")))
                ));
            }
        }
        Ok(())
    }

    /// Gives the next number for a Local.
    ///
    /// # Returns
    ///
    /// The number.
    pub(crate) fn next_id(&mut self) -> i64 {
        self.ids += 1;
        self.ids
    }

    /// Gets the hook for a custom algorithm, making it the first time.
    ///
    /// # Arguments
    ///
    /// * `kind`    - What it computes, such as `checksum`.
    /// * `name`    - The algorithm's qualified name.
    /// * `outputs` - How many values it gives, for an `algorithm`.
    ///
    /// # Returns
    ///
    /// The one hook for `kind` and `name`.
    pub(crate) fn hook(
        &mut self,
        kind: &str,
        name: &str,
        outputs: i64,
    ) -> Shared<Hook> {
        let k = (kind.to_string(), name.to_string());
        if let Some(h) = self.hooks.get(&k) {
            return *h;
        }
        let h = Shared::new(
            &mut self.recs,
            Hook {
                kind: kind.into(),
                name: name.into(),
                ident: String::new(),
                outputs,
                inputs: Vec::new(),
            },
        );
        self.hooks.insert(k, h);
        self.hook_order.push(h);
        h
    }

    /// Takes one definition of an algorithm written in place (a
    /// criterion's, CustomAlgorithm's, CustomAlarm's, transform's,
    /// checksum's or stream's), and gives the name its function is known
    /// by. XTCE's schemas say an algorithm's name "may be ... some other
    /// reference to an outside algorithm", so by default every
    /// definition of one name is one algorithm, with one function
    /// (ambiguous 15); which SpaceSystems a name spans (ambiguous 16) and
    /// what an ExternalAlgorithmSet says of it (ambiguous 17) are read as
    /// `--resolve-open` says.
    ///
    /// # Arguments
    ///
    /// * `d` - The definition.
    ///
    /// # Returns
    ///
    /// The algorithm's name: the name as written, or under
    /// `algorithm-scope:space-system` its qualified name.
    ///
    /// # Errors
    ///
    /// Invalid, where an issue's `reject` (the default for ambiguous 16
    /// and 17) finds the readings differ; Unsupported, if one algorithm
    /// would be used as two kinds, such as a transform and a criterion.
    pub(crate) fn algorithm(&mut self, d: AlgorithmDef<'_>) -> Result<String> {
        let (key, here) = self.defined(&d);
        if self.resolve.is("algorithm-scope", "reject") {
            if let Some(f) = self.by_name.get(d.name) {
                if f.path != *d.path {
                    return crate::resolve::rejected(
                        "algorithm-scope",
                        d.where_,
                        &format!(
                            "algorithm {} is written in SpaceSystem {}, and \
                             one of its name in {} at {}; whether \
                             algorithms of one name in two SpaceSystems \
                             are one algorithm is read both ways \
                             (ambiguous 16)",
                            d.name,
                            qname(d.path),
                            qname(&f.path),
                            f.where_
                        ),
                    );
                }
            }
        }
        self.by_name
            .entry(d.name.to_string())
            .or_insert_with(|| here.clone());
        if self.resolve.is("external-algorithms", "reject") {
            self.external_agrees(&key, &here)?;
        }
        match self.in_place.get(&key) {
            None => {
                self.in_place.insert(key.clone(), here);
            }
            Some(f) if f.def == here.def => {}
            Some(f) if f.kind != here.kind => {
                return unsupported(format!(
                    "{}: algorithm {key} is used as {}, and also as {} at \
                     {}; algorithms of one name are one algorithm, whose \
                     one function can't be both: give them names of their \
                     own",
                    d.where_,
                    kind_text(&here.kind),
                    kind_text(&f.kind),
                    f.where_
                ));
            }
            Some(f) if self.resolve.is("algorithm-names", "reject") => {
                return crate::resolve::rejected(
                    "algorithm-names",
                    d.where_,
                    &format!(
                        "algorithm {key} is defined again, as it is at {}, \
                         and whether algorithms of one name are one \
                         algorithm or several is read both ways (ambiguous \
                         15): give each algorithm a name of its own",
                        f.where_
                    ),
                );
            }
            Some(_) => {}
        }
        Ok(key)
    }

    /// Gives the name an algorithm is known by, and what is kept of its
    /// definition.
    ///
    /// # Arguments
    ///
    /// * `d` - The definition.
    ///
    /// # Returns
    ///
    /// The name: as written, or under `algorithm-scope:space-system` its
    /// qualified name; and the definition.
    fn defined(&self, d: &AlgorithmDef<'_>) -> (String, Defined) {
        let key = if self.resolve.is("algorithm-scope", "space-system") {
            qname(&child(d.path, d.name))
        } else {
            d.name.to_string()
        };
        let here = Defined {
            kind: d.kind.to_string(),
            def: d.def.clone(),
            path: d.path.clone(),
            external: external_names(d.external),
            where_: d.where_.to_string(),
        };
        (key, here)
    }

    /// Checks the ExternalAlgorithmSet of an algorithm that is only
    /// reported, not run, as a verifier's are, against those of the
    /// other definitions of its name, as [`Compiler::algorithm`] does
    /// for one written in place (ambiguous 17).
    ///
    /// # Arguments
    ///
    /// * `d` - The definition.
    ///
    /// # Errors
    ///
    /// Invalid, under `--resolve-open external-algorithms:reject`, the
    /// default, where the readings would differ.
    pub(crate) fn check_external(
        &mut self,
        d: &AlgorithmDef<'_>,
    ) -> Result<()> {
        if !self.resolve.is("external-algorithms", "reject") {
            return Ok(());
        }
        let (key, here) = self.defined(d);
        self.external_agrees(&key, &here)
    }

    /// Checks, under `--resolve-open external-algorithms:reject`, that
    /// reading an algorithm by its name and by its ExternalAlgorithmSet
    /// agree: every definition of a name has the same external
    /// algorithms, and no implementation is given for two names.
    ///
    /// # Arguments
    ///
    /// * `key`  - The algorithm's name, as [`Compiler::algorithm`] gives.
    /// * `here` - This definition.
    ///
    /// # Errors
    ///
    /// Invalid, where the two readings would differ (ambiguous 17).
    fn external_agrees(&mut self, key: &str, here: &Defined) -> Result<()> {
        let why = "whether an ExternalAlgorithmSet or the name says which \
                   code an algorithm is is read both ways (ambiguous 17)";
        let first = self
            .first_external
            .entry(key.to_string())
            .or_insert_with(|| here.clone());
        if first.external != here.external {
            return crate::resolve::rejected(
                "external-algorithms",
                &here.where_,
                &format!(
                    "algorithm {key} has external algorithms that differ \
                     from those it has at {}; {why}",
                    first.where_
                ),
            );
        }
        for e in &here.external {
            match self.by_external.get(e) {
                Some((other, at)) if other != key => {
                    return crate::resolve::rejected(
                        "external-algorithms",
                        &here.where_,
                        &format!(
                            "algorithm {key} has the external algorithm \
                             {e}, which algorithm {other} has too, at \
                             {at}; {why}"
                        ),
                    );
                }
                Some(_) => {}
                None => {
                    self.by_external.insert(
                        e.clone(),
                        (key.to_string(), here.where_.clone()),
                    );
                }
            }
        }
        Ok(())
    }

    /// Notes a warning, once however often it is found.
    ///
    /// # Arguments
    ///
    /// * `message` - What to say.
    pub(crate) fn warn(&mut self, message: String) {
        if !self.warnings.contains(&message) {
            self.warnings.push(message);
        }
    }
}

/// Compiles the mission whose definitions are in several documents, as
/// the Python's `compile_documents` does.
///
/// # Arguments
///
/// * `roots`            - The root SpaceSystem of each document, in the order
///                        given.
/// * `skip_unsupported` - Whether to leave out what can't be compiled instead
///                        of failing.
/// * `resolve`          - How to resolve what XTCE leaves open.
///
/// # Returns
///
/// The mission.
///
/// # Errors
///
/// Unsupported, for what can't be compiled unless `skip_unsupported`;
/// Cycle, for a loop in the documents, always.
pub fn compile_documents(
    roots: Vec<&x::SpaceSystemType>,
    skip_unsupported: bool,
    resolve: crate::resolve::Resolutions,
) -> Result<crate::model::Mission> {
    let mut c = Compiler::new(roots, skip_unsupported)?;
    c.resolve = resolve;
    c.compile()
}

/// Finds a document's elements that hold behaviour, for a build that
/// refuses them: one without the `behaviour` feature.
///
/// # Arguments
///
/// * `text` - The document's text, with any includes in place.
///
/// # Returns
///
/// The elements, as [`crate::behaviour::find`] gives them; none in a
/// build with the feature, which reads them all.
fn behaviour_of(text: &[u8]) -> Vec<crate::behaviour::Found> {
    if crate::behaviour::BUILT {
        Vec::new()
    } else {
        crate::behaviour::find(text)
    }
}

/// A document the parser reads, as messages name it.
#[derive(Debug, Clone)]
pub struct SourceDocument {
    /// Its name, such as its file's.
    pub(crate) name: DocumentName,
    /// Where each of its lines starts.
    pub(crate) lines: Lines,
    /// Its first element outside XTCE 1.3's namespace, if any.
    pub(crate) foreign: Option<crate::namespace::Foreign>,
    /// Where each place in it came from, for a document whose includes
    /// were put in place; `None` when it is one file as read.
    pub(crate) origins: Option<std::sync::Arc<crate::xinclude::Origins>>,
    /// Its elements that hold behaviour, which a build without the
    /// `behaviour` feature refuses unless `--allow-behaviour` allows
    /// them.
    pub(crate) behaviour: Vec<crate::behaviour::Found>,
}

impl SourceDocument {
    /// Describes a document for messages.
    ///
    /// # Arguments
    ///
    /// * `name` - Its name, such as its file's.
    /// * `text` - Its bytes, as they were read.
    ///
    /// # Returns
    ///
    /// The description; its lines are those of the text the bytes decode
    /// to, as reading them found it, or none if they don't decode.
    pub(crate) fn new(name: DocumentName, text: &[u8]) -> SourceDocument {
        let lines = crate::xml::decode(text)
            .map(|d| Lines::new(d.text()))
            .unwrap_or_else(|_| Lines::new(""));
        SourceDocument {
            name,
            lines,
            foreign: crate::namespace::first_foreign(text),
            origins: None,
            behaviour: behaviour_of(text),
        }
    }

    /// Describes a document read into a [`crate::Document`] for messages,
    /// naming each file it was read from where includes were put in
    /// place.
    ///
    /// # Arguments
    ///
    /// * `name` - Its name, such as its file's.
    /// * `doc`  - The document.
    ///
    /// # Returns
    ///
    /// The description.
    pub fn of(name: DocumentName, doc: &crate::Document) -> SourceDocument {
        match doc.origins() {
            None => Self::new(name, doc.input().as_ref()),
            Some(o) => SourceDocument {
                name,
                lines: Lines::default(),
                foreign: o.foreign().cloned(),
                origins: Some(o.clone()),
                behaviour: behaviour_of(doc.input().as_ref()),
            },
        }
    }

    /// Says where a place in the document is: the file it came from,
    /// where includes were put in place, and its line and column there.
    ///
    /// # Arguments
    ///
    /// * `document` - The document's place in the order given, from 0.
    /// * `offset`   - The place, a byte offset into the document as read.
    ///
    /// # Returns
    ///
    /// The place.
    pub(crate) fn location(&self, document: usize, offset: usize) -> Location {
        let (name, (line, column)) = match &self.origins {
            Some(o) => {
                let (file, name, at) = o.place(offset);
                // The top file goes by the name the document was given.
                (if file == 0 { self.name.clone() } else { name }, at)
            }
            None => (self.name.clone(), self.lines.at(offset)),
        };
        Location {
            document,
            name,
            position: Some(Position { line, column }),
        }
    }
}

/// The heading of the list of issues an [`Error::Invalid`] refuses the
/// documents for.
pub(crate) const ISSUES_HEADING: &str = "issues in the XTCE documents:";

/// The heading of the list of what an [`Error::Unsupported`] refuses the
/// documents for.
pub(crate) const UNSUPPORTED_HEADING: &str = "unsupported XTCE constructs:";

/// Makes the error that refuses issues in the documents, listing each
/// once, in the order found. An issue met at several places, such as a
/// type's met again where each value of that type is, is listed at the
/// first, with the others after it.
///
/// # Arguments
///
/// * `errors` - The issues.
///
/// # Returns
///
/// The error.
pub(crate) fn issues_found(errors: &[Issue]) -> Error {
    Error::Invalid(Reason::list(ISSUES_HEADING, merged(errors)))
}

/// Lists each of some issues once, in the order found: one met at several
/// places, such as a type's met again where each value of that type is,
/// is listed at the first, with the others after it.
///
/// # Arguments
///
/// * `errors` - The issues.
///
/// # Returns
///
/// The issues, each once.
pub(crate) fn merged(errors: &[Issue]) -> Vec<Issue> {
    // Each message, with where it was met, in the order first met.
    let mut order: Vec<(&str, Vec<&Option<Location>>)> = Vec::new();
    let mut index: HashMap<&str, usize> = HashMap::new();
    for e in errors {
        let i = *index.entry(&e.message).or_insert_with(|| {
            order.push((&e.message, Vec::new()));
            order.len() - 1
        });
        let places = &mut order[i].1;
        if !places.contains(&&e.location) {
            places.push(&e.location);
        }
    }
    order
        .into_iter()
        .map(|(message, places)| {
            let others: Vec<String> = places[1..]
                .iter()
                .filter_map(|l| l.as_ref().map(Location::to_string))
                .collect();
            let message = if others.is_empty() {
                message.to_string()
            } else {
                format!("{message} (also at {})", others.join(", "))
            };
            Issue::at(places[0].clone(), message)
        })
        .collect()
}

/// Puts text, such as what an issue is in, before what an issue or a
/// refusal says, after where it is.
///
/// # Arguments
///
/// * `e`    - The error.
/// * `text` - The text, such as `meta-command /Sat/C: Interlock: `.
///
/// # Returns
///
/// The error, saying it; a Cycle as it was.
pub(crate) fn prefixed(e: Error, text: &str) -> Error {
    match e {
        e @ Error::Cycle(_) => e,
        e => e.map_reason(|r| r.prefixed(text)),
    }
}

/// One definition of an algorithm written in place, for
/// [`Compiler::algorithm`].
pub(crate) struct AlgorithmDef<'d> {
    /// What its function computes, as [`Compiler::hook`]'s kind, such as
    /// `criterion` or `binary_from`.
    pub(crate) kind: &'d str,
    /// Its name, as written.
    pub(crate) name: &'d str,
    /// The key of the SpaceSystem it is written in.
    pub(crate) path: &'d Key,
    /// What tells its defining element from any other: the element's
    /// address, for one in the documents as read, or for one types copy
    /// as they inherit, the type that writes it and where in it.
    pub(crate) def: String,
    /// Its ExternalAlgorithmSet, if it has one.
    pub(crate) external: Option<&'d x::ExternalAlgorithmSetType>,
    /// Where it is, for messages.
    pub(crate) where_: &'d str,
}

/// What [`Compiler::algorithm`] keeps of an algorithm's first definition.
#[derive(Debug, Clone)]
pub(crate) struct Defined {
    /// What its function computes, as [`AlgorithmDef::kind`].
    pub(crate) kind: String,
    /// What tells its defining element from any other.
    pub(crate) def: String,
    /// The key of the SpaceSystem it is written in.
    pub(crate) path: Key,
    /// Its external algorithms, as [`external_names`] writes them.
    pub(crate) external: Vec<String>,
    /// Where it is, for messages.
    pub(crate) where_: String,
}

/// Writes an ExternalAlgorithmSet as text to compare: each external
/// algorithm's implementationName and algorithmLocation.
///
/// # Arguments
///
/// * `set` - The set, if there is one.
///
/// # Returns
///
/// One text for each, sorted, as the set is unordered; none for no set.
pub(crate) fn external_names(
    set: Option<&x::ExternalAlgorithmSetType>,
) -> Vec<String> {
    let mut v: Vec<String> = set
        .iter()
        .flat_map(|s| s.external_algorithm.iter())
        .map(|e| {
            format!("{} (at {})", e.implementation_name, e.algorithm_location)
        })
        .collect();
    v.sort();
    v
}

/// Says in words what a kind of algorithm is, for messages.
///
/// # Arguments
///
/// * `kind` - The kind, as [`Compiler::hook`] takes it.
///
/// # Returns
///
/// The words, such as "a criterion".
fn kind_text(kind: &str) -> &'static str {
    match kind {
        "algorithm" => "a CustomAlgorithm",
        "alarm" => "a CustomAlarm",
        "binary_from" => "a FromBinaryTransformAlgorithm",
        "binary_to" => "a ToBinaryTransformAlgorithm",
        "bit_invert" => "an InvertAlgorithm",
        "checksum" => "a checksum",
        "criterion" => "a criterion",
        "stream_decode" => "a DecodingAlgorithm",
        "time_from" => "a time's FromBinaryTransformAlgorithm",
        "time_to" => "a time's ToBinaryTransformAlgorithm",
        _ => "an algorithm",
    }
}
