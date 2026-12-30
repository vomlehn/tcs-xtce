//! XInclude in XTCE documents, which `--resolve-open xinclude` governs
//! (incomplete 5 in docs/xtce-issues.rst).
//!
//! The Element Description (CCSDS 660.1-G-2, 4.2.4 and 4.2.5, p. 4-3)
//! and the XTCE 1.3 schema (line 172) say XInclude is available at the
//! SpaceSystem element, the schema giving SpaceSystem the `xml:base`
//! attribute that XInclude puts on what it includes; neither says which
//! of XInclude's features apply, and the schema's content models don't
//! admit `xi:include`.
//!
//! * `xinclude:reject`, the default, refuses any `xi:include` as
//!   unsupported, naming it, its line and the resolution that reads it.
//! * `xinclude:xml` reads XInclude 1.0 (W3C Recommendation, second
//!   edition, 15 November 2006) with `parse="xml"` of a local file only:
//!   an `xi:include` stands where a SpaceSystem may, in a SpaceSystem
//!   after its Header, TelemetryMetaData, CommandMetaData and ServiceSet,
//!   and is replaced by the document element of the file its `href`
//!   names, relative to the including file, which must be a SpaceSystem.
//!   Everything else XInclude has is refused as not supported.
//! * `xinclude:tcsxtce-0` refuses it as tcs-xtce 0 did, as an element the
//!   schema doesn't allow, with a message that says what it is.
//!
//! Includes are put in place in the text, before the document is read
//! into types: what is read is one document, the including file's root
//! element with each include replaced by the included file's root
//! element, and [`Origins`] turns a place in it back into the file, line
//! and column it came from, for every message. Includes are followed
//! depth first; a file that includes itself, directly or through others,
//! is refused, naming each include of the loop, while a file included
//! twice by different paths (a diamond) is not a loop.
//!
//! What is read is the event reader's ([`crate::xml::Reader`]) input, so
//! that the typed callbacks ([`crate::generated::handler`]) and the tree
//! ([`crate::Document`]) both read documents with includes, from
//! [`Expanded::text`].

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::model::DocumentName;
use crate::namespace::{lookup, push_scope, Foreign};
use crate::resolve::Resolutions;
use crate::xml::{decode, unescape, Decoded, Error, Event, Lines, Reader, Tag};

/// XInclude 1.0's namespace.
pub const NAMESPACE: &str = "http://www.w3.org/2001/XInclude";

/// The issue's tag, for `--resolve-open`.
const ISSUE: &str = "xinclude";

/// Why XTCE leaves XInclude open, for messages.
const WHY: &str = "the Element Description (4.2.4 and 4.2.5, p. 4-3) and \
                   the XTCE 1.3 schema (line 172) say XInclude is \
                   available at SpaceSystem without saying which of its \
                   features apply, and the schema's content models don't \
                   admit <xi:include> (incomplete 5)";

/// Where an `xi:include` may stand, for messages.
const PLACE: &str = "an <xi:include> stands for a SpaceSystem, as only a \
                     SpaceSystem may carry the xml:base that XInclude puts \
                     on what it includes, so it may be only where a \
                     SpaceSystem may: in a SpaceSystem, after its Header, \
                     TelemetryMetaData, CommandMetaData and ServiceSet";

/// How `--resolve-open xinclude` reads an `xi:include`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// `reject`: refused as unsupported.
    Reject,
    /// `tcsxtce-0`: refused as an element the schema doesn't allow, as
    /// tcs-xtce 0 refused it.
    Pinned,
    /// `xml`: XInclude 1.0's `parse="xml"` of a local file.
    Xml,
}

impl Mode {
    /// Finds the reading the resolutions choose.
    ///
    /// # Arguments
    ///
    /// * `resolve` - How to resolve what XTCE leaves open.
    ///
    /// # Returns
    ///
    /// The reading.
    fn of(resolve: &Resolutions) -> Mode {
        if resolve.pinned(ISSUE) == Some(0) {
            Mode::Pinned
        } else if resolve.is(ISSUE, "xml") {
            Mode::Xml
        } else {
            Mode::Reject
        }
    }
}

/// One file whose text is in an expanded document.
#[derive(Debug, Clone)]
struct Origin {
    /// Its name, as messages give it: the including file's directory
    /// joined with the `href`, or the top file's name as given.
    name: DocumentName,
    /// Where each of its lines starts.
    lines: Lines,
    /// The file that includes it and the byte offset of the
    /// `xi:include` there; `None` for the top file.
    included_at: Option<(usize, usize)>,
}

/// A run of an expanded document's text that comes from one file.
#[derive(Debug, Clone, Copy)]
struct Part {
    /// Where the run starts in the expanded text.
    start: usize,
    /// The file it comes from, by its place in [`Origins::files`].
    file: usize,
    /// Where the run starts in that file's text.
    offset: usize,
}

/// Where each place in an expanded document came from.
#[derive(Debug, Clone, Default)]
pub struct Origins {
    /// Each file, the top one first.
    files: Vec<Origin>,
    /// The runs of the expanded text, in order.
    parts: Vec<Part>,
    /// The first element outside XTCE 1.3's namespace, as each file has
    /// it by itself, at its place in the expanded text.
    foreign: Option<Foreign>,
}

impl Origins {
    /// Says where each place in a text made from another document came
    /// from, for a document converted from an earlier XTCE version, whose
    /// messages are to name the places in the document as it was written.
    ///
    /// # Arguments
    ///
    /// * `name`     - The document's name, as messages give it.
    /// * `original` - The document's text as it was written.
    /// * `parts`    - Each run of the text made: where it starts in that
    ///                text and where it came from in `original`, in the
    ///                order of their starts, the first starting at 0.
    ///
    /// # Returns
    ///
    /// The origins, with the document as their only file.
    pub fn mapped(
        name: DocumentName,
        original: &str,
        parts: &[(usize, usize)],
    ) -> Origins {
        Origins {
            files: vec![Origin {
                name,
                lines: Lines::new(original),
                included_at: None,
            }],
            parts: parts
                .iter()
                .map(|&(start, offset)| Part {
                    start,
                    file: 0,
                    offset,
                })
                .collect(),
            foreign: None,
        }
    }

    /// Finds the file a place in the expanded text came from.
    ///
    /// # Arguments
    ///
    /// * `offset` - The place, a byte offset into the expanded text.
    ///
    /// # Returns
    ///
    /// The file, by its place in the list of files, and the byte offset
    /// in its own text.
    fn locate(&self, offset: usize) -> (usize, usize) {
        let i = self.parts.partition_point(|p| p.start <= offset).max(1) - 1;
        let p = self.parts[i];
        (p.file, p.offset + offset.saturating_sub(p.start))
    }

    /// Says where a place in the expanded text is in the file it came
    /// from.
    ///
    /// # Arguments
    ///
    /// * `offset` - The place, a byte offset into the expanded text.
    ///
    /// # Returns
    ///
    /// The file, by its place in the list of files, the top one 0; its
    /// name; and the line and column there.
    pub fn place(
        &self,
        offset: usize,
    ) -> (usize, DocumentName, (usize, usize)) {
        let (file, local) = self.locate(offset);
        let f = &self.files[file];
        (file, f.name.clone(), f.lines.at(local))
    }

    /// Gives the first element outside XTCE 1.3's namespace, as each
    /// file has it by itself.
    ///
    /// # Returns
    ///
    /// The element, at its place in the expanded text, or `None`.
    pub fn foreign(&self) -> Option<&Foreign> {
        self.foreign.as_ref()
    }

    /// Moves an error the reader found in the expanded text to the file
    /// it came from.
    ///
    /// # Arguments
    ///
    /// * `text` - The expanded text.
    /// * `e`    - The error, at a line and column of the expanded text,
    ///            or at a line alone (column 0).
    ///
    /// # Returns
    ///
    /// The error at the line and column of the top file, or, for one in
    /// an included file, naming that file, its line and column and the
    /// includes that reach it; an error at a line alone stays at a line
    /// alone in the file it is in.
    pub fn relocate(&self, text: &str, e: Error) -> Error {
        if e.line == 0 || self.files.is_empty() {
            return e;
        }
        // A line alone is placed by its first character that isn't
        // white space, so that a line an included file's root element
        // starts on is in that file.
        let offset = if e.column > 0 {
            offset_of(text, e.line, e.column)
        } else {
            let start = offset_of(text, e.line, 1);
            let line = &text[start..];
            let line = &line[..line.find('\n').unwrap_or(line.len())];
            start + (line.len() - line.trim_start().len())
        };
        let (file, local) = self.locate(offset);
        self.error_in(file, local, e.message, e.column > 0)
    }

    /// Makes an error at a place in one of the files.
    ///
    /// # Arguments
    ///
    /// * `file`    - The file, by its place in the list of files.
    /// * `offset`  - The place, a byte offset into its text.
    /// * `message` - What is wrong.
    /// * `column`  - Whether the place's column is known; where it isn't,
    ///               the error is at its line alone (column 0).
    ///
    /// # Returns
    ///
    /// The error, as [`Origins::wrap`] gives it.
    fn error_in(
        &self,
        file: usize,
        offset: usize,
        message: String,
        column: bool,
    ) -> Error {
        let (line, at) = self.files[file].lines.at(offset);
        self.wrap(
            file,
            Error {
                message,
                line,
                column: if column { at } else { 0 },
            },
        )
    }

    /// Says which file an error at a line of a file is in.
    ///
    /// # Arguments
    ///
    /// * `file` - The file, by its place in the list of files.
    /// * `e`    - The error, at a line and column of that file, or at a
    ///            line alone (column 0).
    ///
    /// # Returns
    ///
    /// The error as it is, for the top file; for an included one, the
    /// error at the line and column of the top file's include that
    /// reaches it, saying the file, its line and column (its line alone
    /// where `e` has no column), and each include on the way.
    fn wrap(&self, file: usize, e: Error) -> Error {
        let Some(mut up) = self.files[file].included_at else {
            return e;
        };
        let at = if e.line == 0 {
            String::new()
        } else if e.column == 0 {
            format!(" at line {}", e.line)
        } else {
            format!(" at {}:{}", e.line, e.column)
        };
        let mut via = String::new();
        while up.0 != 0 {
            let f = &self.files[up.0];
            let (line, column) = f.lines.at(up.1);
            via.push_str(&format!(
                "included at {}: {line}:{column}, which is ",
                f.name
            ));
            up = f.included_at.expect("only the top file has no includer");
        }
        let (line, column) = self.files[0].lines.at(up.1);
        Error {
            message: format!(
                "in {}{at} ({via}included here): {}",
                self.files[file].name, e.message
            ),
            line,
            column,
        }
    }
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

/// A document with its includes put in place.
#[derive(Debug, Clone)]
pub struct Expanded {
    /// The text: the top file's root element, each include replaced by
    /// the root element of what it includes; UTF-8, with no XML
    /// declaration.
    pub text: String,
    /// Where each place in it came from.
    pub origins: Origins,
}

/// An `xi:include` a document has, as a scan finds it.
#[derive(Debug, Clone)]
struct Include {
    /// The byte offset of its start tag.
    start: usize,
    /// The byte offset just past its end.
    end: usize,
    /// Its `href`, as a path, relative or absolute.
    path: PathBuf,
}

/// What a scan finds in a document.
#[derive(Debug, Clone, Default)]
struct Scan {
    /// The byte offsets of the root element's start tag and of the end
    /// of the element.
    root: (usize, usize),
    /// The root element's local name.
    root_name: String,
    /// Its includes, in document order.
    includes: Vec<Include>,
    /// Its first element outside XTCE 1.3's namespace and XInclude's.
    foreign: Option<Foreign>,
}

/// An element open in a scan.
#[derive(Debug, Clone)]
struct Frame {
    /// Its local name.
    local: String,
    /// Whether an `xml:base` is in force at it.
    base: bool,
    /// The include it is, by its place in [`Scan::includes`], if it is
    /// one.
    include: Option<usize>,
    /// Whether it is in XInclude's namespace.
    xi: bool,
    /// Whether an include is among the children read so far.
    after_include: bool,
}

/// Walks a document, finding its includes, as an event handler of the
/// reader would.
///
/// # Arguments
///
/// * `doc`  - The document's text.
/// * `mode` - How `xi:include` is read.
///
/// # Returns
///
/// What the document holds.
///
/// # Errors
///
/// The refusal of the first element of XInclude's namespace, unless
/// `mode` is `Xml` and it is an include read so; or what the reader
/// finds wrong; each with whether an element of XInclude's namespace
/// came before it.
fn scan(doc: &Decoded<'_>, mode: Mode) -> Result<Scan, (Error, bool)> {
    let mut r = Reader::new(doc).map_err(|e| (e, false))?;
    // Only looking for includes: reading the document itself refuses an
    // earlier XTCE version's, or reads it by name.
    r.allow_earlier();
    let root = r.root().map_err(|e| (e, false))?;
    let mut scopes: Vec<HashMap<String, String>> = Vec::new();
    let mut frames: Vec<Frame> = Vec::new();
    let mut found = Scan::default();
    let mut seen = false;
    open(
        &r,
        &root,
        mode,
        &mut scopes,
        &mut frames,
        &mut found,
        &mut seen,
    )?;
    found.root = (root.offset(), 0);
    found.root_name = root.local_name().to_string();
    while let Some(top) = frames.last() {
        let in_xi = top.xi;
        let at = r.reached();
        match r.next_event().map_err(|e| (e, seen))? {
            Event::Start(t) => {
                open(
                    &r,
                    &t,
                    mode,
                    &mut scopes,
                    &mut frames,
                    &mut found,
                    &mut seen,
                )?;
            }
            Event::End => {
                let f = frames.pop().expect("an element is open");
                scopes.pop();
                if let Some(i) = f.include {
                    found.includes[i].end = r.reached();
                    if let Some(p) = frames.last_mut() {
                        p.after_include = true;
                    }
                }
                if frames.is_empty() {
                    found.root.1 = r.reached();
                }
            }
            Event::Text(t) if in_xi && !t.trim().is_empty() => {
                return Err((
                    r.error_at(
                        at,
                        "an <xi:include> holds text, which tcs-xtce \
                         doesn't read in one: take it out",
                    ),
                    true,
                ));
            }
            Event::Text(_) => {}
        }
    }
    r.finish().map_err(|e| (e, seen))?;
    Ok(found)
}

/// Opens an element in a scan.
///
/// # Arguments
///
/// * `r`      - The reader, for its errors.
/// * `tag`    - The element's start tag.
/// * `mode`   - How `xi:include` is read.
/// * `scopes` - The namespace declarations of the open elements.
/// * `frames` - The open elements.
/// * `found`  - What the scan has found.
/// * `seen`   - Whether an element of XInclude's namespace was found.
///
/// # Errors
///
/// As [`scan`]'s.
fn open(
    r: &Reader<'_>,
    tag: &Tag<'_>,
    mode: Mode,
    scopes: &mut Vec<HashMap<String, String>>,
    frames: &mut Vec<Frame>,
    found: &mut Scan,
    seen: &mut bool,
) -> Result<(), (Error, bool)> {
    let ns = push_scope(tag, scopes);
    let local = tag.local_name();
    let at = tag.offset();
    let fail = |m: String, seen: bool| Err((r.error_at(at, m), seen));
    if let Some((prefix, _)) = tag.name.split_once(':') {
        if prefix != "xml" && lookup(scopes, prefix).is_none() {
            return fail(
                format!(
                    "<{}> has the prefix {prefix}, which no xmlns:{prefix} \
                     attribute on it or an element around it binds to a \
                     namespace: declare the namespace",
                    tag.name
                ),
                *seen,
            );
        }
    }
    let parent = frames.last();
    let base = parent.is_some_and(|p| p.base)
        || tag.attrs().flatten().any(|(n, _)| n == "xml:base");
    let xi = ns == NAMESPACE;
    if let Some(p) = parent.filter(|p| p.xi) {
        let what = if xi && local == "fallback" {
            "an <xi:fallback>, which tcs-xtce doesn't support: it reads \
             only an include of a file that is there"
                .to_string()
        } else {
            format!(
                "<{}>, and tcs-xtce reads nothing in an <xi:include>",
                tag.name
            )
        };
        return fail(format!("<{}> holds {what}: take it out", p.local), true);
    }
    let mut include = None;
    if xi {
        *seen = true;
        match local {
            "include" => {
                let i = included(r, tag, parent, base, mode)
                    .map_err(|e| (e, true))?;
                include = Some(found.includes.len());
                found.includes.push(i);
            }
            "fallback" => {
                return fail(
                    format!(
                        "<{}> is outside an <xi:include>, the only place \
                         XInclude 1.0 allows it (3.2)",
                        tag.name
                    ),
                    true,
                );
            }
            _ => {
                return fail(
                    format!(
                        "<{}> is in XInclude's namespace, {NAMESPACE}, \
                         where XInclude 1.0 defines only include and \
                         fallback",
                        tag.name
                    ),
                    true,
                );
            }
        }
    } else {
        if parent.is_some_and(|p| p.after_include) && local != "SpaceSystem" {
            let p = &parent.expect("a parent").local;
            return fail(
                format!(
                    "<{}> follows an <xi:include> in <{p}>; {PLACE}: move \
                     the <xi:include> after it",
                    tag.name
                ),
                true,
            );
        }
        if found.foreign.is_none() && ns != crate::generated::NAMESPACE {
            found.foreign = Some(Foreign {
                offset: at,
                element: tag.name.to_string(),
                namespace: ns,
            });
        }
    }
    frames.push(Frame {
        local: local.to_string(),
        base,
        include,
        xi,
        after_include: false,
    });
    Ok(())
}

/// Reads an `xi:include` as `--resolve-open xinclude` says.
///
/// # Arguments
///
/// * `r`      - The reader, for its errors.
/// * `tag`    - Its start tag.
/// * `parent` - The element it is in, or `None` for the root.
/// * `base`   - Whether an `xml:base` is in force at it.
/// * `mode`   - How `xi:include` is read.
///
/// # Returns
///
/// The include, its end not yet known.
///
/// # Errors
///
/// Its refusal: by `reject` or `tcsxtce-0`, or, by `xml`, where it
/// stands where a SpaceSystem may not, or uses what isn't supported.
fn included(
    r: &Reader<'_>,
    tag: &Tag<'_>,
    parent: Option<&Frame>,
    base: bool,
    mode: Mode,
) -> Result<Include, Error> {
    let at = tag.offset();
    let attr = |name: &str| {
        tag.attrs()
            .flatten()
            .find(|(n, _)| *n == name)
            .map(|(_, v)| unescape(v, true))
    };
    let href = attr("href").transpose().map_err(|m| r.error_at(at, m))?;
    let shown = match &href {
        Some(h) => format!("<{} href={h:?}>", tag.name),
        None => format!("<{}>", tag.name),
    };
    let fail = |m: String| r.error_at(at, format!("{shown}: {m}"));
    match mode {
        Mode::Reject => {
            return Err(r.error_at(
                at,
                crate::resolve::rejection(
                    ISSUE,
                    &shown,
                    &format!(
                        "an XInclude, which tcs-xtce reads only under \
                         \x02--resolve-open xinclude:xml, as {WHY}"
                    ),
                ),
            ));
        }
        Mode::Pinned => {
            let inside = parent.map_or("the document", |p| p.local.as_str());
            return Err(fail(format!(
                "an XInclude, which tcs-xtce 0 didn't read, refusing it as \
                 an element the XTCE schema doesn't allow in <{inside}>, \
                 as \x02--resolve-open xinclude:tcsxtce-0 (or all:tcsxtce-0) \
                 still does, as {WHY}: give \x01--resolve-open xinclude:xml \
                 to read what it includes"
            )));
        }
        Mode::Xml => {}
    }
    match parent {
        Some(p) if p.local == "SpaceSystem" => {}
        Some(p) => {
            return Err(fail(format!("it is in <{}>; {PLACE}", p.local)));
        }
        None => return Err(fail(format!("it is the root element; {PLACE}"))),
    }
    for a in tag.attrs() {
        let (name, raw) = a.map_err(|e| r.error_at(at, e.message))?;
        match name {
            "href" => {}
            "parse" => match unescape(raw, true).as_deref() {
                Ok("xml") => {}
                Ok("text") => {
                    return Err(fail(
                        "parse=\"text\" is not supported: tcs-xtce reads \
                         only parse=\"xml\", which includes a SpaceSystem"
                            .into(),
                    ));
                }
                _ => {
                    return Err(fail(format!(
                        "parse={raw:?} is neither of the values XInclude \
                         1.0 allows (3.1), xml and text; tcs-xtce reads \
                         parse=\"xml\""
                    )));
                }
            },
            "xpointer" | "encoding" | "accept" | "accept-language" => {
                return Err(fail(format!(
                    "{name} is not supported: tcs-xtce reads only href, \
                     naming a whole local file, and parse=\"xml\""
                )));
            }
            "xml:base" => {}
            n if n == "xmlns" || n.starts_with("xmlns:") => {}
            _ => {
                return Err(fail(format!(
                    "tcs-xtce reads only href and parse on an \
                     <xi:include>, not {name}: take it out"
                )));
            }
        }
    }
    if base {
        return Err(fail(
            "an xml:base is in force here, which would change where href \
             is found from, and that is not supported: tcs-xtce finds \
             href from the including file's directory; take the xml:base \
             out"
            .into(),
        ));
    }
    let Some(href) = href else {
        return Err(fail(
            "it has no href, which XInclude 1.0 reads as this document \
             itself, reached by an xpointer, which is not supported: give \
             href, naming the file to include"
                .into(),
        ));
    };
    let path = local_path(&href).map_err(fail)?;
    Ok(Include {
        start: at,
        end: at,
        path,
    })
}

/// Reads an `href` that names a local file, refusing anything else.
///
/// # Arguments
///
/// * `href` - The `href`, its references replaced.
///
/// # Returns
///
/// The file's path, relative or absolute, its `%`-escapes decoded.
///
/// # Errors
///
/// Why it doesn't name a local file as tcs-xtce reads one.
fn local_path(href: &str) -> Result<PathBuf, String> {
    if href.is_empty() {
        return Err("an empty href names this document itself, which \
                    XInclude 1.0 makes a loop: name another file"
            .into());
    }
    if href.contains('#') {
        return Err("it has a fragment identifier (#), which XInclude 1.0 \
                    makes a fatal error (3.1): take it out"
            .into());
    }
    if href.contains('?') {
        return Err("it has a query (?), which no local file has: name a \
                    local file"
            .into());
    }
    let scheme = href.split_once(':').map(|(s, _)| s).filter(|s| {
        let mut c = s.chars();
        c.next().is_some_and(|f| f.is_ascii_alphabetic())
            && c.all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c))
    });
    let path = match scheme {
        Some(s) if s.eq_ignore_ascii_case("file") => {
            let rest = &href[s.len() + 1..];
            if let Some(p) = rest.strip_prefix("//localhost/") {
                format!("/{p}")
            } else if let Some(p) = rest.strip_prefix("///") {
                format!("/{p}")
            } else {
                return Err(format!(
                    "{href:?} is not a file: URL that tcs-xtce reads, \
                     file:///path or file://localhost/path, or names \
                     another host: name a local file"
                ));
            }
        }
        Some(s) => {
            return Err(format!(
                "it is a {s}: URL, and tcs-xtce includes only local files: \
                 copy the document here and name its file"
            ));
        }
        None if href.starts_with("//") => {
            return Err("it names a host (//), and tcs-xtce includes only \
                        local files: name a local file"
                .into());
        }
        None => href.to_string(),
    };
    let bytes = path.as_bytes();
    for (i, _) in path.match_indices('%') {
        let hex = bytes.get(i + 1..i + 3);
        if !hex.is_some_and(|h| h.iter().all(u8::is_ascii_hexdigit)) {
            return Err(format!(
                "{href:?} has a % not followed by two hexadecimal digits, \
                 which a URI escapes a character with: write a % as %25"
            ));
        }
    }
    let decoded = percent_encoding::percent_decode_str(&path)
        .decode_utf8()
        .map_err(|_| {
            format!("{href:?} escapes bytes that aren't UTF-8 (%XX)")
        })?;
    if decoded.contains('\0') {
        return Err(format!("{href:?} escapes a NUL (%00)"));
    }
    Ok(PathBuf::from(decoded.into_owned()))
}

/// Refuses an `xi:include` in a document read without a file to find
/// what it includes from, or by a reading that refuses it.
///
/// # Arguments
///
/// * `doc`     - The document's text.
/// * `resolve` - How to resolve what XTCE leaves open.
///
/// # Errors
///
/// The refusal of the first element of XInclude's namespace, if the
/// reader finds it before anything else wrong; what else is wrong is
/// left to reading the document, which finds it.
pub fn refuse(doc: &Decoded<'_>, resolve: &Resolutions) -> Result<(), Error> {
    let mode = Mode::of(resolve);
    match scan(doc, mode) {
        Err((e, true)) => Err(e),
        Err((_, false)) => Ok(()),
        Ok(s) => match s.includes.first() {
            None => Ok(()),
            Some(i) => {
                let r = Reader::new(doc)?;
                Err(r.error_at(
                    i.start,
                    format!(
                        "<xi:include href={:?}>: this document was given as \
                         its bytes, not read from a file, so there is no \
                         directory to find what it includes from: read it \
                         from its file, as tcs-xtce's command line or \
                         Document::read_at with its path does, or put the \
                         SpaceSystem it includes in its place",
                        i.path.display().to_string()
                    ),
                ))
            }
        },
    }
}

/// Puts a document's includes in place, as `--resolve-open xinclude`
/// says.
///
/// # Arguments
///
/// * `doc`     - The document's text.
/// * `path`    - The file it was read from, which its includes are
///               found from and messages name it by; `None` for a
///               document given as bytes, whose includes are refused.
/// * `resolve` - How to resolve what XTCE leaves open.
///
/// # Returns
///
/// The document with its includes in place, or `None` if it has none,
/// or the reader finds something wrong before any, which reading the
/// document reports.
///
/// # Errors
///
/// The refusal of an include, by the reading or as not supported; an
/// included file that can't be read, isn't XML the reader takes, or
/// whose root element isn't a SpaceSystem, at its line; and a loop of
/// includes, naming each.
pub fn expand(
    doc: &Decoded<'_>,
    path: Option<&Path>,
    resolve: &Resolutions,
) -> Result<Option<Expanded>, Error> {
    let mode = Mode::of(resolve);
    let found = match scan(doc, mode) {
        Ok(s) => s,
        Err((e, true)) => return Err(e),
        Err((_, false)) => return Ok(None),
    };
    if found.includes.is_empty() {
        return Ok(None);
    }
    let Some(path) = path else {
        refuse(doc, resolve)?;
        return Ok(None);
    };
    let mut b = Builder {
        text: String::with_capacity(doc.text().len() * 2),
        origins: Origins::default(),
        chain: Vec::new(),
    };
    b.origins.files.push(Origin {
        name: DocumentName::file(path),
        lines: Lines::new(doc.text()),
        included_at: None,
    });
    let top = std::fs::canonicalize(path).unwrap_or_else(|_| path.into());
    b.chain.push((top, 0, 0));
    b.splice(0, doc.text(), &found, path, mode)?;
    Ok(Some(Expanded {
        text: b.text,
        origins: b.origins,
    }))
}

/// Builds an expanded document.
struct Builder {
    /// The text so far.
    text: String,
    /// Where its places came from.
    origins: Origins,
    /// The includes being followed, from the top file: each file's
    /// canonical path, its place in the list of files, and the byte
    /// offset in it of the include being followed from it.
    chain: Vec<(PathBuf, usize, usize)>,
}

impl Builder {
    /// Copies a run of a file's text.
    ///
    /// # Arguments
    ///
    /// * `file`    - The file, by its place in the list of files.
    /// * `text`    - Its text.
    /// * `from`    - Where the run starts.
    /// * `to`      - Where it ends.
    /// * `foreign` - The file's first element outside XTCE 1.3's
    ///               namespace, if any.
    fn copy(
        &mut self,
        file: usize,
        text: &str,
        from: usize,
        to: usize,
        foreign: Option<&Foreign>,
    ) {
        let start = self.text.len();
        self.origins.parts.push(Part {
            start,
            file,
            offset: from,
        });
        if let Some(f) = foreign.filter(|f| (from..to).contains(&f.offset)) {
            if self.origins.foreign.is_none() {
                self.origins.foreign = Some(Foreign {
                    offset: start + f.offset - from,
                    ..f.clone()
                });
            }
        }
        self.text.push_str(&text[from..to]);
    }

    /// Copies a file's root element, its includes replaced by what they
    /// include, depth first.
    ///
    /// # Arguments
    ///
    /// * `file`  - The file, by its place in the list of files.
    /// * `text`  - Its text.
    /// * `found` - What a scan found in it.
    /// * `path`  - Its path, which its includes are found from.
    /// * `mode`  - How `xi:include` is read.
    ///
    /// # Errors
    ///
    /// As [`expand`]'s.
    fn splice(
        &mut self,
        file: usize,
        text: &str,
        found: &Scan,
        path: &Path,
        mode: Mode,
    ) -> Result<(), Error> {
        let mut at = found.root.0;
        for inc in &found.includes {
            self.copy(file, text, at, inc.start, found.foreign.as_ref());
            let target = if inc.path.is_absolute() {
                inc.path.clone()
            } else {
                path.parent().unwrap_or(Path::new("")).join(&inc.path)
            };
            let name = target.display().to_string();
            let here = |b: &Builder, m: String| {
                b.origins.error_in(file, inc.start, m, true)
            };
            let canonical = std::fs::canonicalize(&target).map_err(|e| {
                here(
                    self,
                    format!(
                        "can't read {name}, which this \
                                    <xi:include> includes: {e}"
                    ),
                )
            })?;
            if let Some(i) = self.chain.iter().position(|c| c.0 == canonical) {
                return Err(self.loop_error(i, file, inc.start, &name));
            }
            let bytes = std::fs::read(&target).map_err(|e| {
                here(
                    self,
                    format!(
                        "can't read {name}, which this \
                                    <xi:include> includes: {e}"
                    ),
                )
            })?;
            let child = self.origins.files.len();
            let decoded = decode(&bytes);
            self.origins.files.push(Origin {
                name: DocumentName::from(name.as_str()),
                lines: decoded
                    .as_ref()
                    .map_or_else(|_| Lines::new(""), |d| Lines::new(d.text())),
                included_at: Some((file, inc.start)),
            });
            let decoded = decoded.map_err(|e| self.origins.wrap(child, e))?;
            let inner = scan(&decoded, mode)
                .map_err(|(e, _)| self.origins.wrap(child, e))?;
            if inner.root_name != "SpaceSystem" {
                return Err(self.origins.error_in(
                    child,
                    inner.root.0,
                    format!(
                        "its root element is <{}>, and {PLACE}, so what it \
                         includes must be a SpaceSystem: include a \
                         document whose root element is <SpaceSystem>",
                        inner.root_name
                    ),
                    true,
                ));
            }
            self.chain.last_mut().expect("the top file").2 = inc.start;
            self.chain.push((canonical, child, 0));
            self.splice(child, decoded.text(), &inner, &target, mode)?;
            self.chain.pop();
            at = inc.end;
        }
        self.copy(file, text, at, found.root.1, found.foreign.as_ref());
        Ok(())
    }

    /// Makes the error for a loop of includes.
    ///
    /// # Arguments
    ///
    /// * `from`   - Where in the chain the file the loop returns to is.
    /// * `file`   - The file whose include closes the loop.
    /// * `offset` - Where that include is in it.
    /// * `name`   - The name of the file it includes.
    ///
    /// # Returns
    ///
    /// The error, naming each include of the loop in order.
    fn loop_error(
        &mut self,
        from: usize,
        file: usize,
        offset: usize,
        name: &str,
    ) -> Error {
        self.chain.last_mut().expect("the top file").2 = offset;
        let o = &self.origins;
        let links: Vec<String> = self.chain[from..]
            .iter()
            .enumerate()
            .map(|(j, &(_, f, at))| {
                let next = self
                    .chain
                    .get(from + j + 1)
                    .map_or(name, |c| o.files[c.1].name.as_str());
                let (line, column) = o.files[f].lines.at(at);
                format!("{}: {line}:{column} includes {next}", o.files[f].name)
            })
            .collect();
        debug_assert_eq!(self.chain.last().map(|c| c.1), Some(file));
        Error::new(format!(
            "XInclude loop: {}: a document can't include itself, even \
             through others; remove one of these includes",
            links.join(", ")
        ))
    }
}
