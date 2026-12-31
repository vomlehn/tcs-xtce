//! Checks each XTCE document against OMG's schema for its version, with
//! libxml2 (through `tcsxtce-validate`), before it is read: a document
//! the schema doesn't allow is refused, every place the schema refuses
//! listed, in plain words, before anything else is said of it.
//!
//! The version is found from the namespace: a document whose elements
//! are all in XTCE 1.3's namespace is checked against the XTCE 1.3
//! schema. A document with an element in any other namespace isn't
//! checked here: reading it refuses it, naming the element, unless
//! `--match-implementation element-namespace:yamcs` reads elements by
//! their names alone, and no schema says what such a document may hold.
//! [`check`] checks a document against XTCE 1.2's schema for a program
//! that has found it is one.
//!
//! The schema is OMG's, which OMG doesn't allow to be shipped with
//! tcs-xtce: it is found on this machine, as [`crate::omg`] says, and a
//! document is refused, saying where to download the schema and where to
//! save it, when it isn't there. Each schema is read once, the first
//! time a document of its version is checked, and kept while the program
//! runs. Nothing is fetched from the network.
//!
//! What is checked is the document as read, with what it includes put
//! in place, as XInclude has it checked; the places are given in the
//! files they came from. Where libxml2 can't read a document as XML,
//! this crate's own reader says why, as it did before documents were
//! checked; only if it reads the document is libxml2's reason given.
//!
//! The XTCE 1.3 schema's pattern for references with a path to an
//! array's entry or an aggregate's member
//! (`ExpandedNameReferenceWithPathType`), read literally, refuses a
//! one-character name before an index or a member, such as `T[2]` or
//! `T.m`, which its own description allows (contradictory 89 in
//! docs/xtce-issues.rst). libxml2 accepts them, so the check here does
//! too, and `--resolve-open path-short-name` decides, as the document is
//! read, as it did before documents were checked.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};

use tcsxtce_validate::{Problem, Schema, DOMAIN_NAMESPACE, DOMAIN_PARSER};

use crate::resolve::Resolutions;
use crate::xinclude::Origins;
use crate::xml::{Decoded, Error, Event, Lines, Reader, Result, Tag};

/// An XTCE version whose schema a document can be checked against.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Version {
    /// XTCE 1.2, of 2018.
    V1_2,
    /// XTCE 1.3, of 2025.
    V1_3,
}

impl Version {
    /// Gives the namespace documents of this version are in.
    ///
    /// # Returns
    ///
    /// The namespace's URI.
    pub fn namespace(self) -> &'static str {
        match self {
            Version::V1_2 => "http://www.omg.org/spec/XTCE/20180204",
            Version::V1_3 => "http://www.omg.org/spec/XTCE/20250214",
        }
    }

    /// Gives the version's name.
    ///
    /// # Returns
    ///
    /// Such as `1.3`.
    pub fn name(self) -> &'static str {
        match self {
            Version::V1_2 => "1.2",
            Version::V1_3 => "1.3",
        }
    }

    /// Gives where OMG publishes the version's schema.
    ///
    /// # Returns
    ///
    /// The schema's URL.
    pub fn schema_url(self) -> &'static str {
        match self {
            Version::V1_2 => {
                "https://www.omg.org/spec/XTCE/20180204/SpaceSystem.xsd"
            }
            Version::V1_3 => {
                "https://www.omg.org/spec/XTCE/20250214/SpaceSystem.xsd"
            }
        }
    }

    /// Gives the name the schema's file is kept by.
    ///
    /// # Returns
    ///
    /// Such as `xtce-1.3.xsd`.
    pub fn file_name(self) -> String {
        format!("xtce-{}.xsd", self.name())
    }
}

/// Why a document was refused: because the XML couldn't be read, or
/// because it was read and broke its schema, or its schema couldn't be
/// had.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// libxml2 couldn't read the document as XML; what it said.
    Unreadable(Error),
    /// The document breaks its schema; every place it does.
    Invalid(Invalid),
    /// The schema couldn't be found or read; why.
    Refused(Error),
}

/// One place a document breaks its schema.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Found {
    /// What is wrong there, at its place in the file it came from.
    error: Error,
    /// Where, in bytes in the checked text, the element's start tag and
    /// its end tag are, each from its `<` to after its `>` (the same span
    /// twice for an empty element); `None` where the element couldn't be
    /// found.
    tags: Option<[(usize, usize); 2]>,
}

/// Every place a document breaks its schema, in the order libxml2 found
/// them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invalid {
    /// Each place.
    found: Vec<Found>,
    /// The schema's version.
    version: Version,
    /// The schema's file.
    path: PathBuf,
}

impl Invalid {
    /// Gives the refusal as one error: the first place as its place, and
    /// every other place after it.
    ///
    /// # Returns
    ///
    /// The error.
    pub fn error(&self) -> Error {
        let all = self.found.iter().map(|f| f.error.clone()).collect();
        combine(all, self.version, &self.path)
    }

    /// Gives the refusal as one error led by this crate's own reader's
    /// refusal, where that is at an element the schema refuses: the
    /// reader's words say more of what it found than the schema's. The
    /// schema's other places follow it.
    ///
    /// # Arguments
    ///
    /// * `text` - The checked text.
    /// * `own`  - The reader's refusal, at its place in `text`.
    ///
    /// # Returns
    ///
    /// The error, with `own` still at its place in `text`; `None` where
    /// `own` isn't at an element the schema refuses.
    pub fn led_by(&self, text: &str, own: &Error) -> Option<Error> {
        if own.line == 0 {
            return None;
        }
        let at = offset_of(text, own.line, own.column.max(1));
        // In a tag of the element; else just after one, where the reader
        // finds an element ends too soon; else, for a place libxml2 could
        // give only by its line, on that line.
        let within = |f: &Found| {
            f.tags.is_some_and(|tags| {
                tags.iter().any(|&(from, to)| from <= at && at < to)
            })
        };
        let after = |f: &Found| {
            f.tags
                .is_some_and(|tags| tags.iter().any(|&(_, to)| at == to))
        };
        let on_line = |f: &Found| f.tags.is_none() && f.error.line == own.line;
        let k = self
            .found
            .iter()
            .position(within)
            .or_else(|| self.found.iter().position(after))
            .or_else(|| self.found.iter().position(on_line))?;
        let mut all = vec![own.clone()];
        all.extend(
            self.found
                .iter()
                .enumerate()
                .filter(|&(i, _)| i != k)
                .map(|(_, f)| f.error.clone()),
        );
        Some(combine(all, self.version, &self.path))
    }
}

/// Each schema read, by its file, kept while the program runs.
static SCHEMAS: OnceLock<Mutex<HashMap<PathBuf, Arc<Schema>>>> =
    OnceLock::new();

/// Finds and reads a version's schema, the first time it is asked for
/// from its file.
///
/// # Arguments
///
/// * `version` - The version.
/// * `resolve` - The settings, whose schema directory is looked in first.
///
/// # Returns
///
/// The schema, and the file it was read from.
///
/// # Errors
///
/// Says where to download the schema and where to save it, if it isn't
/// on this machine; or why it can't be read.
pub fn schema(
    version: Version,
    resolve: &Resolutions,
) -> Result<(Arc<Schema>, PathBuf)> {
    let what = format!("the XTCE {} schema", version.name());
    let name = version.file_name();
    let found = crate::omg::find(
        &name,
        version.schema_url(),
        &what,
        resolve.schema_dir(),
    )
    .map_err(Error::new)?;
    let path = match found {
        Ok(p) => p,
        Err(m) => {
            let looked: Vec<String> =
                m.looked.iter().map(|p| p.display().to_string()).collect();
            return Err(Error::new(format!(
                "{what} isn't on this machine, and tcs-xtce checks every \
                 XTCE {v} document against it before reading it. OMG \
                 doesn't allow it to be shipped with tcs-xtce, so download \
                 it yourself from {} and save it as {}, or give \
                 \x01--schema-dir naming a directory that holds it as {name} \
                 (looked for: {})",
                m.url,
                m.path.display(),
                looked.join(", "),
                v = version.name(),
            )));
        }
    };
    let cache = SCHEMAS.get_or_init(|| Mutex::new(HashMap::new()));
    let mut cache = cache
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(s) = cache.get(&path) {
        return Ok((s.clone(), path));
    }
    let shown = path.display().to_string();
    let text = std::fs::read_to_string(&path).map_err(|e| {
        Error::new(format!(
            "{what} at {shown} can't be read ({e}): make it readable, or \
             download it again from {} and save it there",
            version.schema_url()
        ))
    })?;
    let s = Schema::read(&text, &shown).map_err(|ps| {
        let said: Vec<String> = ps
            .iter()
            .map(|p| format!("line {}: {}", p.line, p.message))
            .collect();
        Error::new(format!(
            "{shown} isn't a schema libxml2 can use ({}): it should be \
             {what}, as OMG publishes it; delete it, and download it again \
             from {} and save it there",
            said.join("; "),
            version.schema_url()
        ))
    })?;
    let s = Arc::new(s);
    cache.insert(path.clone(), s.clone());
    Ok((s, path))
}

/// Checks a document against its version's schema, if its elements are
/// all in XTCE 1.3's namespace; see the module's documentation.
///
/// # Arguments
///
/// * `doc`     - The document's text, with what it includes in place.
/// * `resolve` - The settings, whose schema directory is looked in first.
/// * `origins` - Where each place in the text came from, for a document
///               whose includes were put in place, or `None`.
///
/// # Returns
///
/// Nothing, if the document is allowed or isn't checked.
///
/// # Errors
///
/// The refusal, as [`check`] gives it.
pub fn check_document(
    doc: &Decoded<'_>,
    resolve: &Resolutions,
    origins: Option<&Origins>,
) -> std::result::Result<(), Refusal> {
    let foreign = match origins {
        Some(o) => o.foreign().is_some(),
        None => crate::namespace::first_foreign_in(doc).is_some(),
    };
    if foreign {
        return Ok(());
    }
    check(doc, Version::V1_3, resolve, origins)
}

/// Checks a document against a version's schema.
///
/// # Arguments
///
/// * `doc`     - The document's text, with what it includes in place.
/// * `version` - The version whose schema it is checked against.
/// * `resolve` - The settings, whose schema directory is looked in first.
/// * `origins` - Where each place in the text came from, for a document
///               whose includes were put in place, or `None`.
///
/// # Returns
///
/// Nothing, if the schema allows the document.
///
/// # Errors
///
/// [`Refusal::Unreadable`] with what libxml2 said, if it couldn't read
/// the XML; otherwise [`Refusal::Refused`], listing every place the
/// schema refuses, the first as the error's place, or saying why the
/// schema couldn't be had.
pub fn check(
    doc: &Decoded<'_>,
    version: Version,
    resolve: &Resolutions,
    origins: Option<&Origins>,
) -> std::result::Result<(), Refusal> {
    let (schema, path) = schema(version, resolve).map_err(Refusal::Refused)?;
    let text = doc.text();
    let problems = match schema.validate(text.as_bytes(), "the document") {
        Ok(()) => return Ok(()),
        Err(ps) => ps,
    };
    let unreadable = problems.iter().all(|p| p.domain == DOMAIN_PARSER);
    let lines = Lines::new(text);
    let prefix = xtce_prefix(doc);
    let excused = excused_by_readings(&problems, resolve);
    let mut found: Vec<Found> = Vec::new();
    let mut seen: Vec<Option<String>> = Vec::new();
    for p in &problems {
        if excused.contains(&(p.node_path.clone(), attribute_named(p))) {
            continue;
        }
        // An identity constraint's complaint at a node already refused,
        // such as a key whose field is the value refused, says nothing
        // more.
        if p.code == IDC && seen.contains(&p.node_path) {
            continue;
        }
        seen.push(p.node_path.clone());
        let at = p.node_path.as_deref().and_then(|n| place(doc, n));
        let mut message = words(p, at.as_ref(), &prefix, version);
        if alias_reading_takes(p) {
            message.push_str(
                "; or, if it names an item through an alias's namespace, \
                 as namespace:alias, which XTCE 1.3 reserves ':' for, give \
                 \x01--resolve-open alias-refs:namespace to read it so",
            );
        }
        // At the element or attribute the node path names; else where
        // libxml2 says, which for a problem found in checking against a
        // schema is a line alone (column 0): that is given as it is,
        // with no column, rather than a column guessed at.
        let offset = at
            .as_ref()
            .map(|a| attribute(p, a).map_or(a.offset, |x| x.2))
            .or_else(|| {
                (p.line > 0 && p.column > 0).then(|| {
                    offset_of(text, p.line as usize, p.column as usize)
                })
            });
        let e = match offset {
            Some(o) => {
                let (line, column) = lines.at(o);
                Error {
                    message,
                    line,
                    column,
                }
            }
            None if p.line > 0 => Error {
                message,
                line: p.line as usize,
                column: 0,
            },
            None => Error::new(message),
        };
        found.push(Found {
            error: match origins {
                Some(o) => o.relocate(text, e),
                None => e,
            },
            tags: at.map(|a| a.tags),
        });
    }
    if found.is_empty() {
        return Ok(());
    }
    let invalid = Invalid {
        found,
        version,
        path,
    };
    Err(if unreadable {
        Refusal::Unreadable(invalid.error())
    } else {
        Refusal::Invalid(invalid)
    })
}

/// Names the attribute a problem is about, as libxml2 writes it.
///
/// # Arguments
///
/// * `p` - The problem.
///
/// # Returns
///
/// The attribute's name, such as `parameterRef` or
/// `{http://www.w3.org/XML/1998/namespace}lang`; `None` for an element's
/// text or content.
fn attribute_named(p: &Problem) -> Option<String> {
    quoted(&p.message, ", attribute '").map(str::to_string)
}

/// Finds the values a chosen `--resolve-open` reading accepts though the
/// schema refuses them, so that the reading, not the schema, decides.
///
/// Under `alias-refs:namespace` (contradictory 70), a reference may name
/// an item by an alias, as `namespace:alias`, which no pattern of the
/// schema's references allows, since none allows a `:`. A reference the
/// schema's pattern refuses is excused when it holds a `:` and is one
/// the pattern allows once each step's `namespace:` is read as one
/// character of a name, so that the alias stands as the rest of the
/// name: `ops:v2:T1` as `NT1`, and `/S/ops:A[2]` as `/S/NA[2]`. The
/// reader then judges the alias, as it did before documents were
/// checked.
///
/// # Arguments
///
/// * `problems` - What libxml2 reported.
/// * `resolve`  - The readings chosen.
///
/// # Returns
///
/// Each excused value's node path and attribute, as [`attribute_named`]
/// gives it; every problem there, the pattern's and the type's that
/// follows it, is left out.
fn excused_by_readings(
    problems: &[Problem],
    resolve: &Resolutions,
) -> Vec<(Option<String>, Option<String>)> {
    if !resolve.is("alias-refs", "namespace") {
        return Vec::new();
    }
    problems
        .iter()
        .filter(|p| alias_reading_takes(p))
        .map(|p| (p.node_path.clone(), attribute_named(p)))
        .collect()
}

/// Says whether a value the schema's pattern refuses is one that
/// `--resolve-open alias-refs:namespace` reads: it holds a `:`, and the
/// pattern allows it once each step's `namespace:` is read as one
/// character of a name (see
/// [`excused_by_readings`]).
///
/// # Arguments
///
/// * `p` - What libxml2 reported.
///
/// # Returns
///
/// Whether it is such a pattern refusal.
fn alias_reading_takes(p: &Problem) -> bool {
    if p.code != PATTERN || p.domain == DOMAIN_PARSER {
        return false;
    }
    let (Some(value), Some(pattern)) = (&p.str1, &p.str2) else {
        return false;
    };
    if !value.contains(':') {
        return false;
    }
    // Each step's namespace stands as one character of a name, so that
    // the alias is judged as the rest of the name, and whether a name of
    // one character may have an index or a member is left to
    // path-short-name, as the reader leaves it (contradictory 89).
    let names: Vec<String> = value
        .split('/')
        .map(|step| match step.rsplit_once(':') {
            Some((_, alias)) => format!("N{alias}"),
            None => step.to_string(),
        })
        .collect();
    crate::regex::compile_pattern(pattern)
        .is_ok_and(|dfa| dfa_accepts(&dfa, &names.join("/")))
}

/// Says whether an automaton accepts the whole of a string.
///
/// # Arguments
///
/// * `dfa` - The automaton.
/// * `s`   - The string.
///
/// # Returns
///
/// Whether it does.
fn dfa_accepts(dfa: &crate::model::Dfa, s: &str) -> bool {
    crate::packet::dfa_accepts(
        &dfa.starts,
        &dfa.trans,
        &dfa.accept,
        s.as_bytes(),
    )
}

/// Reads a document checked against its schema first, as reading a whole
/// document does: [`check_document`], then the reading.
///
/// # Arguments
///
/// * `doc`     - The document's text, with what it includes in place.
/// * `resolve` - The settings, whose schema directory is looked in first.
/// * `origins` - Where each place in the text came from, for a document
///               whose includes were put in place, or `None`.
/// * `read`    - Reads the document, giving errors at places in the text.
///
/// # Returns
///
/// What `read` gives.
///
/// # Errors
///
/// The refusal of a document the schema doesn't allow, without reading
/// it; or what `read` gives, moved to the file it came from; or, where
/// libxml2 couldn't read the XML and `read` did, what libxml2 said.
pub fn checked<T>(
    doc: &Decoded<'_>,
    resolve: &Resolutions,
    origins: Option<&Origins>,
    read: impl FnOnce() -> Result<T>,
) -> Result<T> {
    let placed = |e: Error| match origins {
        Some(o) => o.relocate(doc.text(), e),
        None => e,
    };
    match check_document(doc, resolve, origins) {
        Ok(()) => read().map_err(placed),
        Err(Refusal::Refused(e)) => Err(e),
        // The reader's own refusal, where it is at an element the schema
        // refuses, says more of what it found there: it leads.
        Err(Refusal::Invalid(invalid)) => Err(match read() {
            Err(own) => match invalid.led_by(doc.text(), &own) {
                Some(e) => placed(e),
                None => invalid.error(),
            },
            Ok(_) => invalid.error(),
        }),
        Err(Refusal::Unreadable(e)) => match read() {
            Err(own) => Err(placed(own)),
            Ok(_) => Err(e),
        },
    }
}

/// libxml2's `XML_SCHEMAV_CVC_IDC`: an identity constraint (a key, a
/// unique constraint or a key reference) broken.
const IDC: i32 = 1877;

/// libxml2's code for a value its type's pattern doesn't match,
/// XML_SCHEMAV_CVC_PATTERN_VALID.
const PATTERN: i32 = 1839;

/// Makes one error of each place refused.
///
/// # Arguments
///
/// * `placed`  - Each place, as an error there, in the order found.
/// * `version` - The version whose schema refused them.
/// * `path`    - The schema's file.
///
/// # Returns
///
/// The first, at its place, with the others listed after it, each with
/// its line and column, or its line alone where its column isn't known.
fn combine(
    mut placed: Vec<Error>,
    version: Version,
    path: &std::path::Path,
) -> Error {
    let rest = placed.split_off(1.min(placed.len()));
    let mut first = placed.pop().unwrap_or_else(|| {
        Error::new(format!(
            "the XTCE {} schema refuses the document, and libxml2 said \
             nothing of why",
            version.name()
        ))
    });
    if !rest.is_empty() {
        first.message.push_str(&format!(
            "\n  and {} more place{} the XTCE {} schema ({}) refuses:",
            rest.len(),
            if rest.len() == 1 { "" } else { "s" },
            version.name(),
            path.display()
        ));
        for e in rest {
            if e.line > 0 && e.column > 0 {
                first.message.push_str(&format!(
                    "\n  line {}, column {}: {}",
                    e.line, e.column, e.message
                ));
            } else if e.line > 0 {
                first
                    .message
                    .push_str(&format!("\n  line {}: {}", e.line, e.message));
            } else {
                first.message.push_str(&format!("\n  {}", e.message));
            }
        }
    }
    first
}

/// Where a problem is in the document: the start tag of the element it
/// is at.
#[derive(Debug, Clone)]
struct Place {
    /// Where the start tag starts, in bytes from the text's start.
    offset: usize,
    /// The element's name, as written.
    element: String,
    /// Its parent's name, as written; `None` for the root.
    parent: Option<String>,
    /// Each of its attributes: its name and value as written, and where
    /// its name starts, in bytes from the text's start.
    attrs: Vec<(String, String, usize)>,
    /// Its text as written, with its references, where it holds text
    /// and no element; `None` otherwise.
    text: Option<String>,
    /// Where its start tag and its end tag are, as [`Found::tags`] holds
    /// them.
    tags: [(usize, usize); 2],
}

/// Lists a start tag's attributes, as [`Place::attrs`] holds them.
///
/// # Arguments
///
/// * `doc` - The document's text, which the tag is in.
/// * `tag` - The start tag.
///
/// # Returns
///
/// Each attribute's name and value, as written, and where its name
/// starts.
fn attributes(doc: &str, tag: &Tag<'_>) -> Vec<(String, String, usize)> {
    let base = doc.as_ptr() as usize;
    tag.attrs()
        .flatten()
        .map(|(n, v)| {
            (n.to_string(), v.to_string(), n.as_ptr() as usize - base)
        })
        .collect()
}

/// Gives a value as written, with each tab and line break shown as an
/// escape (`\t`, `\n`, `\r`), so that white space a message names can
/// be seen.
///
/// # Arguments
///
/// * `v` - The value.
///
/// # Returns
///
/// The value to show.
fn shown(v: &str) -> String {
    v.replace('\t', "\\t")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
}

/// Finds the element a node path from libxml2 names.
///
/// # Arguments
///
/// * `doc`  - The document.
/// * `path` - The path, as `xmlGetNodePath` writes it: `/` and a step for
///            each element, each its name as written, or `*` for one in
///            a default namespace, with `[n]` where it has siblings so
///            named; an attribute, text or other node last.
///
/// # Returns
///
/// The element, or `None` if the path can't be followed.
fn place(doc: &Decoded<'_>, path: &str) -> Option<Place> {
    let mut steps: Vec<(&str, usize)> = Vec::new();
    for s in path.split('/').skip(1) {
        if s.starts_with('@') || s.contains('(') {
            break;
        }
        let (name, n) = match s.split_once('[') {
            Some((n, i)) => (n, i.strip_suffix(']')?.parse().ok()?),
            None => (s, 1),
        };
        steps.push((name, n));
    }
    let matches = |step: &str, name: &str| step == "*" || step == name;
    let mut r = Reader::new(doc).ok()?;
    // The document may be in any version the schema checked it against,
    // XTCE 1.2's included: the reader only finds places in it here.
    r.allow_earlier();
    let root = r.root().ok()?;
    let (first, _) = *steps.first()?;
    if !matches(first, root.name) {
        return None;
    }
    let text = doc.text();
    let mut found = Place {
        offset: root.offset(),
        element: root.name.to_string(),
        parent: None,
        attrs: attributes(text, &root),
        text: None,
        tags: [(0, 0); 2],
    };
    // How deep the reader is, the root 1; the element found so far is at
    // `at`; each step counts the children of that element it names.
    let mut depth = 1;
    let mut at = 1;
    let mut count = 0;
    let mut step = 1;
    while step < steps.len() {
        match r.next_event().ok()? {
            Event::Start(t) => {
                depth += 1;
                if depth == at + 1 && matches(steps[step].0, t.name) {
                    count += 1;
                    if count == steps[step].1 {
                        found = Place {
                            offset: t.offset(),
                            element: t.name.to_string(),
                            parent: Some(found.element),
                            attrs: attributes(text, &t),
                            text: None,
                            tags: [(0, 0); 2],
                        };
                        at = depth;
                        count = 0;
                        step += 1;
                    }
                }
            }
            Event::End => {
                depth -= 1;
                if depth < at {
                    return None;
                }
            }
            Event::Text(_) => {}
        }
    }
    // Where its end tag ends: after the end of the element found.
    while depth >= at {
        match r.next_event().ok()? {
            Event::Start(_) => depth += 1,
            Event::End => depth -= 1,
            Event::Text(_) => {}
        }
    }
    let end = r.reached();
    let start_end = found.offset + text[found.offset..].find('>')? + 1;
    let end_start = if end <= start_end {
        found.offset
    } else {
        text[..end].rfind("</")?
    };
    found.tags = [(found.offset, start_end), (end_start, end)];
    // The element's text as written, from the end of its start tag to
    // the start of its end tag, where it holds no element.
    if let Some(start) = text[found.offset..].find('>') {
        let start = found.offset + start + 1;
        if !text[..start].ends_with("/>") {
            if let Some(end) = text[start..].find('<') {
                let inner = &text[start..start + end];
                if text[start + end..].starts_with("</") {
                    found.text = Some(inner.to_string());
                }
            }
        }
    }
    Some(found)
}

/// Finds the byte offset of a line and column.
///
/// # Arguments
///
/// * `text`   - The text.
/// * `line`   - The 1-based line.
/// * `column` - The 1-based column, counting characters.
///
/// # Returns
///
/// The offset; the end of the line or text where they don't reach.
fn offset_of(text: &str, line: usize, column: usize) -> usize {
    let start = if line <= 1 {
        0
    } else {
        text.match_indices('\n')
            .nth(line - 2)
            .map_or(text.len(), |(i, _)| i + 1)
    };
    let rest = &text[start..];
    let end = rest.find('\n').unwrap_or(rest.len());
    start
        + rest[..end]
            .char_indices()
            .nth(column.saturating_sub(1))
            .map_or(end, |(i, _)| i)
}

/// Finds the prefix the document writes XTCE's elements with: its root
/// element's.
///
/// # Arguments
///
/// * `doc` - The document.
///
/// # Returns
///
/// The prefix with its colon, such as `xtce:`, or nothing for the
/// default namespace.
fn xtce_prefix(doc: &Decoded<'_>) -> String {
    Reader::new(doc)
        .ok()
        .and_then(|mut r| r.root().ok().map(|t| t.name.to_string()))
        .and_then(|n| n.split_once(':').map(|(p, _)| format!("{p}:")))
        .unwrap_or_default()
}

/// Gives a name libxml2 writes as `{namespace}local` as the document
/// would write it.
///
/// # Arguments
///
/// * `clark`  - The name, with its namespace in braces, or without one.
/// * `prefix` - The prefix the document writes XTCE's elements with.
///
/// # Returns
///
/// `prefix:local` for a name in an XTCE namespace, `xml:local` for one in
/// XML's, the name alone for one in none, and the local name with its
/// namespace said after it for any other.
fn written(clark: &str, prefix: &str) -> String {
    let Some(rest) = clark.strip_prefix('{') else {
        return clark.to_string();
    };
    let Some((ns, local)) = rest.split_once('}') else {
        return clark.to_string();
    };
    if ns.starts_with("http://www.omg.org/spec/XTCE/")
        || ns == "http://www.omg.org/space/xtce"
    {
        format!("{prefix}{local}")
    } else if ns == "http://www.w3.org/XML/1998/namespace" {
        format!("xml:{local}")
    } else {
        format!("{local} (in the namespace {ns})")
    }
}

/// Finds the text between a marker and the next quote in a message of
/// libxml2's, such as the name after `attribute '`.
///
/// # Arguments
///
/// * `message` - The message.
/// * `marker`  - What comes just before the text.
///
/// # Returns
///
/// The text, or `None` if the marker isn't there.
fn quoted<'m>(message: &'m str, marker: &str) -> Option<&'m str> {
    let start = message.find(marker)? + marker.len();
    let len = message[start..].find('\'')?;
    Some(&message[start..start + len])
}

/// Lists the elements libxml2 says it expected, as the document would
/// write them.
///
/// # Arguments
///
/// * `message` - libxml2's message.
/// * `prefix`  - The prefix the document writes XTCE's elements with.
///
/// # Returns
///
/// "one of <A>, <B> or <C>", or "<A>", or `None` if it lists none.
fn expected(message: &str, prefix: &str) -> Option<String> {
    let start = message
        .find("Expected is one of ( ")
        .map(|i| i + "Expected is one of ( ".len())
        .or_else(|| {
            message
                .find("Expected is ( ")
                .map(|i| i + "Expected is ( ".len())
        })?;
    let end = message[start..].find(" )")? + start;
    let names: Vec<String> = message[start..end]
        .split(", ")
        .map(|n| format!("<{}>", written(n.trim(), prefix)))
        .collect();
    Some(match names.len() {
        0 => return None,
        1 => names[0].clone(),
        n => {
            format!("one of {} or {}", names[..n - 1].join(", "), names[n - 1])
        }
    })
}

/// Says in plain words what a value of an XML Schema or XTCE type is,
/// for one that isn't.
///
/// # Arguments
///
/// * `ty` - The type, as libxml2 names it, such as `xs:boolean`.
///
/// # Returns
///
/// What a value of it is, such as "true, false, 1 or 0".
fn type_words(ty: &str) -> String {
    let local = ty.rsplit([':', '}']).next().unwrap_or(ty);
    match local {
        "boolean" => "true, false, 1 or 0".to_string(),
        "double" | "float" | "decimal" => {
            "a number, such as 12, -0.5 or 1.5e3".to_string()
        }
        "long" => "a whole number from -9223372036854775808 to \
                   9223372036854775807"
            .to_string(),
        "int" => "a whole number from -2147483648 to 2147483647".to_string(),
        "integer" => "a whole number, such as 12 or -3".to_string(),
        "nonNegativeInteger" => "a whole number, 0 or more".to_string(),
        "positiveInteger" => "a whole number, 1 or more".to_string(),
        "unsignedLong" | "unsignedInt" | "unsignedShort" | "unsignedByte" => {
            format!("a whole number, 0 or more, that fits an {local}")
        }
        "NonNegativeLongType" => {
            "a whole number from 0 to 9223372036854775807".to_string()
        }
        "PositiveLongType" => {
            "a whole number from 1 to 9223372036854775807".to_string()
        }
        "hexBinary" => "an even number of hexadecimal digits, such as \
                        0A1F, with no 0x before them"
            .to_string(),
        "dateTime" => {
            "a date and time, such as 2026-12-25T12:00:00Z".to_string()
        }
        "duration" | "RelativeTimeType" => {
            "a duration, such as PT1S, PT0.5S or P1DT2H".to_string()
        }
        "ByteOrderType" => "mostSignificantByteFirst, \
                            leastSignificantByteFirst, or byte numbers from \
                            0 to 15 separated by commas with no spaces, such \
                            as 3,2,1,0"
            .to_string(),
        "EpochType" => "a date, such as 1970-01-01, a date and time, such \
                        as 1970-01-01T00:00:00Z, or one of TAI, J2000, UNIX \
                        and GPS"
            .to_string(),
        "FixedIntegerValueType" => "a whole number, such as 12, or 0x then \
                                    hexadecimal digits, 0o then octal \
                                    digits, or 0b then binary digits"
            .to_string(),
        "anyURI" => "a URI".to_string(),
        "language" => "a language tag, such as en or en-GB".to_string(),
        _ => format!("a value of the schema's type {}", written(ty, "")),
    }
}

/// Says in plain words what an XTCE schema pattern allows.
///
/// # Arguments
///
/// * `pattern` - The pattern, as the schema writes it.
///
/// # Returns
///
/// What it allows, or `None` for one this crate doesn't know.
fn pattern_words(pattern: &str) -> Option<&'static str> {
    // Each pattern of the XTCE 1.3 schema, with the type it is in; see
    // the schema's simple types of these names.
    const NAME: &str = r"[^.\[\]:/ \t]+";
    const EXPANDED_NO_PATH: &str =
        r"([^\.\[\]:/ \t]+(\[[0-9]+\])*(\.[^\.\[\]:/ \t]+(\[[0-9]+\])*)*)";
    const WITH_PATH: &str = r"(/?(|\.{1,2}/|[^.\[\]:/ \t]+))*[^.\[\]:/ \t]+";
    const EXPANDED_WITH_PATH: &str = concat!(
        r"(/?(|\.{1,2}/|[^.\[\]:/ \t]+))*[^.\[\]:/ \t]+",
        r"([^\.\[\]:/ \t]+(\[[0-9]+\])*(\.[^\.\[\]:/ \t]+(\[[0-9]+\])*)*)*"
    );
    const BYTE_ORDER: &str = concat!(
        "(0|1|2|3|4|5|6|7|8|9|10|11|12|13|14|15)",
        "(,(0|1|2|3|4|5|6|7|8|9|10|11|12|13|14|15))*"
    );
    Some(match pattern {
        // NameType and NameReferenceNoPathType.
        NAME => {
            "a name: one or more characters, none of them '.', '[', ']', \
             ':', '/', a space or a tab"
        }
        // ExpandedNameReferenceNoPathType.
        EXPANDED_NO_PATH => {
            "a name, which may be followed by indexes such as [2] and by \
             members such as .Field; no path, and no ':', space or tab"
        }
        // NameReferenceWithPathType.
        WITH_PATH => {
            "a name, which may have a path before it: SpaceSystem names, \
             '.' and '..', each followed by '/', with '/' first for the \
             root; no ':', '[', ']', space or tab"
        }
        // ExpandedNameReferenceWithPathType.
        EXPANDED_WITH_PATH => {
            "a name, which may have a path before it (SpaceSystem names, \
             '.' and '..', each followed by '/', with '/' first for the \
             root) and may be followed by indexes such as [2] and by \
             members such as .Field; no ':', space or tab"
        }
        // BinaryType.
        r"0[bB][0-1]+" => "0b followed by binary digits, such as 0b1011",
        // OctalType.
        r"0[oO][0-7]+" => "0o followed by octal digits, such as 0o17",
        // HexadecimalType.
        r"0[xX][0-9a-fA-F]+" => {
            "0x followed by hexadecimal digits, such as 0x1F"
        }
        // ByteOrderArbitraryType.
        BYTE_ORDER => {
            "byte numbers from 0 to 15 separated by commas, with no \
             spaces, such as 1,0"
        }
        _ => return None,
    })
}

/// Says whether a value is written as XML Schema writes an
/// `xs:duration`: an optional `-`, `P`, then years, months and days, then
/// `T` and hours, minutes and seconds, each a number followed by its
/// letter, in that order, with at least one, and a `T` only before a time
/// (W3C, "XML Schema Definition Language (XSD) 1.1 Part 2: Datatypes",
/// 2012, 3.3.6, <https://www.w3.org/TR/xmlschema11-2/#duration>).
/// A number is digits, and only the seconds may have a fraction, with
/// digits on at least one side of its `.`.
///
/// # Arguments
///
/// * `v` - The value.
///
/// # Returns
///
/// Whether it is so written, whatever its size.
fn is_duration(v: &str) -> bool {
    let v = v.strip_prefix('-').unwrap_or(v);
    let Some(rest) = v.strip_prefix('P') else {
        return false;
    };
    let (date, time) = match rest.split_once('T') {
        Some((d, t)) if !t.is_empty() => (d, Some(t)),
        Some(_) => return false,
        None => (rest, None),
    };
    // Each part's numbers and letters, in order, each letter once.
    let parts = |s: &str, letters: &[char], fraction: bool| -> Option<usize> {
        let mut next = 0;
        let mut count = 0;
        let mut number = String::new();
        for c in s.chars() {
            if c.is_ascii_digit() || (fraction && c == '.') {
                number.push(c);
                continue;
            }
            let at = letters.iter().position(|&l| l == c)?;
            let digits = number.chars().filter(char::is_ascii_digit).count();
            let points = number.matches('.').count();
            if at < next
                || digits == 0
                || points > 1
                || (points == 1 && c != 'S')
            {
                return None;
            }
            next = at + 1;
            count += 1;
            number.clear();
        }
        number.is_empty().then_some(count)
    };
    let Some(d) = parts(date, &['Y', 'M', 'D'], false) else {
        return false;
    };
    let t = match time {
        None => 0,
        Some(t) => match parts(t, &['H', 'M', 'S'], true) {
            Some(n) if n > 0 => n,
            _ => return false,
        },
    };
    d + t > 0
}

/// Finds the attribute a problem is about among its element's.
///
/// # Arguments
///
/// * `p`  - The problem.
/// * `at` - Its element.
///
/// # Returns
///
/// The attribute's name and value as written, and where its name starts;
/// `None` where the problem names no attribute, or none of the element's.
fn attribute<'p>(
    p: &Problem,
    at: &'p Place,
) -> Option<&'p (String, String, usize)> {
    let clark = quoted(&p.message, ", attribute '")?;
    let local = clark.rsplit_once('}').map_or(clark, |(_, l)| l);
    at.attrs.iter().find(|(n, _, _)| {
        let (prefix, name) = n.split_once(':').unwrap_or(("", n));
        // An attribute with no prefix is in no namespace, which libxml2
        // writes without braces.
        name == local && prefix.is_empty() != clark.starts_with('{')
    })
}

/// Puts a problem libxml2 found into plain words: what was found, where,
/// what the schema expects, and how to put it right, naming things as
/// the document writes them.
///
/// # Arguments
///
/// * `p`       - The problem.
/// * `at`      - The element it is at, if it could be found.
/// * `prefix`  - The prefix the document writes XTCE's elements with.
/// * `version` - The version whose schema refuses it.
///
/// # Returns
///
/// The words.
fn words(
    p: &Problem,
    at: Option<&Place>,
    prefix: &str,
    version: Version,
) -> String {
    let schema = format!("the XTCE {} schema", version.name());
    let m = p.message.as_str();
    let element = at
        .map(|a| a.element.clone())
        .or_else(|| quoted(m, "Element '").map(|e| written(e, prefix)));
    let el = element.as_deref().unwrap_or("this element");
    let attr = quoted(m, ", attribute '").map(|a| written(a, prefix));
    // The value as written where it can be found, since libxml2 gives it
    // with its white space normalised, a tab or line break a space.
    let written_value = match at {
        Some(a) if attr.is_some() => attribute(p, a).map(|x| x.1.clone()),
        Some(a) => a.text.clone(),
        None => None,
    };
    let value = shown(
        written_value
            .as_deref()
            .unwrap_or(p.str1.as_deref().unwrap_or("")),
    );
    let value = value.as_str();
    // Where a value is: an attribute of the element, or its text.
    let holder = match &attr {
        Some(a) => format!("attribute {a} of <{el}>"),
        None => format!("the text of <{el}>"),
    };
    let fix_value = "correct the value";
    let bound = p.str2.as_deref().unwrap_or("");
    match p.code {
        _ if p.domain == DOMAIN_NAMESPACE => format!(
            "this breaks the rules of XML namespaces, which libxml2 checks \
             as it reads the document: {m}; declare the namespace with an \
             xmlns attribute, or correct the prefix"
        ),
        _ if p.domain == DOMAIN_PARSER => format!(
            "this isn't XML that libxml2 can read: {m}; correct the XML \
             here"
        ),
        // XML_SCHEMAV_CVC_DATATYPE_VALID_1_2_1, _2 and _3.
        1824..=1826 => {
            let ty = quoted(m, " type '").unwrap_or("");
            let local = ty.rsplit([':', '}']).next().unwrap_or(ty);
            if matches!(local, "duration" | "RelativeTimeType")
                && is_duration(value)
            {
                // libxml2 holds a duration's days in a long and its
                // seconds in a double, and refuses one beyond them.
                return format!(
                    "{holder} is \"{value}\", a duration too long for \
                     libxml2, which checks the document against {schema}, \
                     to hold; tcs-xtce takes only times below 2^63 \
                     seconds; write a shorter one"
                );
            }
            format!(
                "{holder} is \"{value}\", which isn't {}: {schema} requires \
                 one there; {fix_value}",
                type_words(ty)
            )
        }
        // XML_SCHEMAV_CVC_LENGTH_VALID, _MINLENGTH_ and _MAXLENGTH_.
        1830 => format!(
            "{holder} is \"{value}\", and {schema} requires it to be \
             exactly {bound} long; {fix_value}"
        ),
        1831 => format!(
            "{holder} is \"{value}\", shorter than {schema} allows, which \
             is at least {bound}; {fix_value}"
        ),
        1832 => format!(
            "{holder} is \"{value}\", longer than {schema} allows, which \
             is at most {bound}; {fix_value}"
        ),
        // XML_SCHEMAV_CVC_MININCLUSIVE_VALID to _MAXEXCLUSIVE_.
        1833 => format!(
            "{holder} is {value}, less than {bound}, the least {schema} \
             allows there; write {bound} or more"
        ),
        1834 => format!(
            "{holder} is {value}, more than {bound}, the most {schema} \
             allows there; write {bound} or less"
        ),
        1835 => format!(
            "{holder} is {value}, and {schema} allows only values more \
             than {bound} there; write a larger one"
        ),
        1836 => format!(
            "{holder} is {value}, and {schema} allows only values less \
             than {bound} there; write a smaller one"
        ),
        // XML_SCHEMAV_CVC_TOTALDIGITS_VALID and _FRACTIONDIGITS_.
        1837 | 1838 => format!(
            "{holder} is {value}, with more digits than {schema} allows \
             there ({bound}); {fix_value}"
        ),
        // XML_SCHEMAV_CVC_PATTERN_VALID.
        1839 => {
            let allows = pattern_words(bound).map_or_else(
                || format!("a value its pattern {bound} matches"),
                str::to_string,
            );
            format!(
                "{holder} is \"{value}\", which isn't {allows}, as {schema} \
                 requires there (its pattern {bound}); {fix_value}"
            )
        }
        // XML_SCHEMAV_CVC_ENUMERATION_VALID.
        1840 => {
            let set = bound.replace('\'', "");
            format!(
                "{holder} is \"{value}\", which isn't one of the values \
                 {schema} allows there: {set}; write one of those, spelled \
                 as there, for case matters"
            )
        }
        // XML_SCHEMAV_CVC_COMPLEX_TYPE_2_1: an element that must be
        // empty.
        1841 => format!(
            "<{el}> has content, and {schema} requires it to be empty: \
             remove what is inside it, writing it as <{el}/>"
        ),
        // XML_SCHEMAV_CVC_COMPLEX_TYPE_2_2 and XML_SCHEMAV_CVC_TYPE_3_1_2:
        // elements in an element that may hold only text.
        1842 | 1828 => format!(
            "<{el}> holds elements, and {schema} allows only text in it: \
             remove the elements inside it"
        ),
        // XML_SCHEMAV_CVC_COMPLEX_TYPE_2_3: text among elements.
        1843 => format!(
            "<{el}> holds text, and {schema} allows only elements in it, \
             with nothing but whitespace between them: remove the text"
        ),
        // XML_SCHEMAV_CVC_ELT_1: a root no declaration matches.
        1845 => format!(
            "the document's root element is <{el}>, and {schema} allows \
             only <{prefix}SpaceSystem> as the root of a document in its \
             namespace: an XTCE document is one SpaceSystem"
        ),
        // XML_SCHEMAV_CVC_COMPLEX_TYPE_3_2_1 and _3_2_2: an attribute
        // the element's type doesn't have.
        1866 | 1867 => {
            let a = attr.clone().unwrap_or_else(|| value.to_string());
            format!(
                "<{el}> has an attribute {a}, which {schema} doesn't allow \
                 on <{el}>: remove it, or correct its name if it is \
                 misspelt (case matters)"
            )
        }
        // XML_SCHEMAV_CVC_COMPLEX_TYPE_4: a required attribute missing.
        1868 => format!(
            "<{el}> has no {value} attribute, which {schema} requires on \
             it: add {value}=\"...\" with its value"
        ),
        // XML_SCHEMAV_ELEMENT_CONTENT: an element out of place, or
        // missing.
        1871 => {
            let want = expected(m, prefix);
            let parent = at
                .and_then(|a| a.parent.as_deref())
                .map_or_else(String::new, |p| format!(", in <{p}>"));
            if m.contains("Missing child") {
                format!(
                    "<{el}> ends too soon: {schema} requires more in it, \
                     and expects {} next; add what is missing, in the \
                     order the schema gives",
                    want.unwrap_or_else(|| "another element".to_string())
                )
            } else {
                match want {
                    Some(w) => format!(
                        "<{el}> isn't allowed here{parent}: {schema} \
                         expects {w} at this place; move <{el}> to where \
                         the schema allows it, or remove it, or correct \
                         its name if it is misspelt (case matters)"
                    ),
                    None => format!(
                        "<{el}> isn't allowed here{parent}: {schema} \
                         allows nothing more at this place; remove it, or \
                         move it to where the schema allows it"
                    ),
                }
            }
        }
        // XML_SCHEMAV_CVC_IDC: a key, unique constraint or key
        // reference broken.
        IDC => {
            let name = quoted(m, "identity-constraint '")
                .or_else(|| quoted(m, "keyref '"))
                .map(|n| written(n, ""))
                .unwrap_or_default();
            let keys = p
                .str1
                .as_deref()
                .unwrap_or("")
                .trim_start_matches('[')
                .trim_end_matches(']')
                .to_string();
            if m.contains("Duplicate key-sequence") {
                format!(
                    "<{el}> is identified by {keys}, as an earlier one is, \
                     and {schema}'s constraint {name} requires each to be \
                     identified uniquely: give it a name of its own"
                )
            } else if m.contains("No match found") {
                format!(
                    "<{el}> refers to {keys}, which nothing {schema}'s key \
                     reference {name} requires it to match is called: \
                     correct the reference, or add what it names"
                )
            } else {
                format!(
                    "<{el}> lacks what {schema}'s constraint {name} \
                     identifies it by, such as its name: add it"
                )
            }
        }
        _ => format!(
            "{schema} doesn't allow this at <{el}>; libxml2 says: {m} \
             (libxml2 error {}); correct the document as it says",
            p.code
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_given_as_written() {
        let ns = "http://www.omg.org/spec/XTCE/20250214";
        assert_eq!(written(&format!("{{{ns}}}Parameter"), ""), "Parameter");
        assert_eq!(
            written(&format!("{{{ns}}}Parameter"), "xtce:"),
            "xtce:Parameter"
        );
        assert_eq!(
            written("{http://www.w3.org/XML/1998/namespace}base", ""),
            "xml:base"
        );
        assert_eq!(written("bogus", ""), "bogus");
    }

    #[test]
    fn expected_elements_are_listed_in_words() {
        let ns = "http://www.omg.org/spec/XTCE/20250214";
        let m = format!(
            "Element 'X': This element is not expected. Expected is one of \
             ( {{{ns}}}A, {{{ns}}}B, {{{ns}}}C )."
        );
        assert_eq!(expected(&m, "").unwrap(), "one of <A>, <B> or <C>");
        let m = format!("Missing child element(s). Expected is ( {{{ns}}}A ).");
        assert_eq!(expected(&m, "x:").unwrap(), "<x:A>");
    }

    /// Makes a problem as libxml2 reports one at an attribute of <E>.
    ///
    /// # Arguments
    ///
    /// * `code`    - Its code.
    /// * `message` - libxml2's words, after the element and attribute.
    /// * `str1`    - Its first string, the value.
    /// * `str2`    - Its second string, the facet's bound.
    ///
    /// # Returns
    ///
    /// The problem.
    fn at_attribute(
        code: i32,
        message: &str,
        str1: &str,
        str2: &str,
    ) -> Problem {
        Problem {
            level: tcsxtce_validate::Level::Error,
            domain: tcsxtce_validate::DOMAIN_VALIDITY,
            code,
            message: format!("Element 'E', attribute 'a': {message}"),
            file: None,
            line: 1,
            column: 0,
            node_path: Some("/*".to_string()),
            str1: Some(str1.to_string()),
            str2: Some(str2.to_string()),
            str3: None,
            int1: 0,
        }
    }

    #[test]
    fn each_kind_libxml2_reports_is_put_in_words() {
        // The kinds the XTCE 1.3 schema can't give, each with the words
        // that must be in its message; the others are tested on
        // documents in tests/schema_validation.rs.
        let cases: &[(i32, &str, &str, &str, &[&str])] = &[
            (
                1825,
                "'x' is not a valid value of the list type 'T'.",
                "x",
                "",
                &["attribute a of <E> is \"x\"", "the schema's type T"],
            ),
            (
                1826,
                "'x' is not a valid value of the union type 'xs:long'.",
                "x",
                "",
                &["a whole number from -9223372036854775808"],
            ),
            (
                1830,
                "[facet 'length'] wrong length.",
                "ab",
                "3",
                &["is \"ab\"", "exactly 3 long"],
            ),
            (
                1831,
                "[facet 'minLength'] too short.",
                "ab",
                "3",
                &["shorter than", "at least 3"],
            ),
            (
                1832,
                "[facet 'maxLength'] too long.",
                "abcd",
                "3",
                &["longer than", "at most 3"],
            ),
            (
                1834,
                "[facet 'maxInclusive'] too big.",
                "101",
                "100",
                &["is 101, more than 100", "write 100 or less"],
            ),
            (
                1835,
                "[facet 'minExclusive'] too small.",
                "0",
                "0",
                &["only values more than 0", "a larger one"],
            ),
            (
                1836,
                "[facet 'maxExclusive'] too big.",
                "9",
                "9",
                &["only values less than 9", "a smaller one"],
            ),
            (
                1837,
                "[facet 'totalDigits'] too many.",
                "12345",
                "4",
                &["more digits than", "(4)"],
            ),
            (
                1838,
                "[facet 'fractionDigits'] too many.",
                "1.234",
                "2",
                &["more digits than", "(2)"],
            ),
            (
                1839,
                "[facet 'pattern'] no match.",
                "x",
                "[0-9]+",
                &["a value its pattern [0-9]+ matches"],
            ),
            (
                1842,
                "Element content is not allowed.",
                "",
                "",
                &["<E> holds elements", "allows only text"],
            ),
            (
                1828,
                "Element content is not allowed.",
                "",
                "",
                &["<E> holds elements"],
            ),
            (
                1867,
                "The attribute 'a' is not allowed.",
                "a",
                "",
                &["<E> has an attribute a", "remove it"],
            ),
            (
                1877,
                "No match found for key-sequence ['x'] of keyref '{n}k'.",
                "['x']",
                "",
                &["refers to 'x'", "key reference k"],
            ),
            (
                1877,
                "Not all fields of key identity-constraint '{n}k' evaluate \
                    to a node.",
                "",
                "",
                &["lacks what", "constraint k"],
            ),
            (
                1999,
                "Something new.",
                "",
                "",
                &["libxml2 says: Element", "(libxml2 error 1999)"],
            ),
        ];
        for (code, message, str1, str2, says) in cases {
            let p = at_attribute(*code, message, str1, str2);
            let w = words(&p, None, "", Version::V1_3);
            for s in *says {
                assert!(w.contains(s), "{code}: wants {s:?} in {w}");
            }
        }
        let mut p = at_attribute(76, "Opening and ending tag mismatch", "", "");
        p.domain = DOMAIN_PARSER;
        let w = words(&p, None, "", Version::V1_3);
        assert!(w.contains("isn't XML that libxml2 can read"), "{w}");
    }

    #[test]
    fn durations_are_recognised_as_xml_schema_writes_them() {
        for d in [
            "P1Y",
            "PT1S",
            "-P1DT2H",
            "PT.25S",
            "PT5.S",
            "P1Y2M3DT4H5M6.5S",
            "P18446744073709551616D",
        ] {
            assert!(is_duration(d), "{d}");
        }
        for d in [
            "P",
            "PT",
            "1S",
            "P1S",
            "PT1H2D",
            "P1M1Y",
            "PT1.5M",
            "PT.S",
            "10 seconds",
            "P1DT",
        ] {
            assert!(!is_duration(d), "{d}");
        }
    }

    #[test]
    fn node_paths_are_followed() {
        let text = "<a xmlns='n'><b/><c><d/><d><e/></d></c></a>";
        let doc = crate::xml::decode(text.as_bytes()).unwrap();
        let p = place(&doc, "/*/*[2]/*[2]/*").unwrap();
        assert_eq!(p.element, "e");
        assert_eq!(p.parent.as_deref(), Some("d"));
        assert_eq!(p.offset, text.find("<e/>").unwrap());
        let p = place(&doc, "/*/*[2]/*[2]/@x").unwrap();
        assert_eq!(p.element, "d");
        assert!(place(&doc, "/*/*[3]").is_none());
    }
}
