//! Minimal, allocation-conscious XML writer and pull reader: the one XML
//! reader of tcsxtce-parse, which the typed callbacks, the tree and the
//! digest all read with.
//!
//! The writer appends directly into a managed [`Buffer`].  The reader works
//! in place over the bytes of a buffer: tag names, attribute values and text
//! are borrowed slices of the input and are only copied when they are stored
//! into a generated data structure.

use std::borrow::Cow;

use crate::buffer::Buffer;
use crate::value::Value;
pub use tcsxtce::error::{Error, Result};

/// The XML Schema instance namespace, whose hints for finding a schema
/// may be given on any element.
const XSI_NAMESPACE: &str = "http://www.w3.org/2001/XMLSchema-instance";

/// The local names of the attributes in [`XSI_NAMESPACE`] that are
/// accepted and ignored on any element, whatever prefix is bound to it:
/// XML Schema's hints for finding a schema.
const XSI_ATTRIBUTES: [&str; 2] =
    ["schemaLocation", "noNamespaceSchemaLocation"];

/// A type that maps to an XML element.
pub trait XmlElement: Sized {
    /// Writes `self` as an element named `tag`.
    ///
    /// # Arguments
    ///
    /// * `w`   - The writer the element goes to.
    /// * `tag` - The element's name.
    ///
    /// # Errors
    ///
    /// Fails if `self` breaks a constraint of the schema, such as the
    /// number of times an element may occur.
    fn write_xml(&self, w: &mut Writer<'_>, tag: &str) -> Result<()>;
    /// Reads the element whose start tag `tag` has just been consumed.
    ///
    /// # Arguments
    ///
    /// * `r`   - The reader, positioned just after the start tag; the
    ///           element's end tag is consumed too.
    /// * `tag` - The element's start tag.
    ///
    /// # Returns
    ///
    /// The value the element holds.
    ///
    /// # Errors
    ///
    /// Fails if the XML is malformed or the element is not a valid `Self`.
    fn read_xml<'a>(r: &mut Reader<'a>, tag: &Tag<'a>) -> Result<Self>;
}

impl<T: XmlElement> XmlElement for Box<T> {
    fn write_xml(&self, w: &mut Writer<'_>, tag: &str) -> Result<()> {
        (**self).write_xml(w, tag)
    }

    fn read_xml<'a>(r: &mut Reader<'a>, tag: &Tag<'a>) -> Result<Self> {
        T::read_xml(r, tag).map(Box::new)
    }
}

/// Checks the number of occurrences of a repeated element before writing.
///
/// # Arguments
///
/// * `len`  - The number of occurrences.
/// * `min`  - The fewest allowed.
/// * `max`  - The most allowed, or `None` if unbounded.
/// * `what` - The element's name, for the error message.
///
/// # Errors
///
/// Fails if `len` is below `min` or above `max`.
pub fn check_count(
    len: usize,
    min: usize,
    max: Option<usize>,
    what: &str,
) -> Result<()> {
    if len < min || max.is_some_and(|m| len > m) {
        let max = max.map_or("unbounded".to_owned(), |m| m.to_string());
        return Err(Error::new(format!(
            "{what}: {len} occurrences, expected {min}..{max}"
        )));
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Writer
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
enum Last {
    Nothing,
    Start,
    Text,
    End,
}

/// Streams XML into a [`Buffer`].
pub struct Writer<'b> {
    buf: &'b mut Buffer,
    scratch: String,
    depth: usize,
    open: bool,
    last: Last,
    indent: bool,
    root_ns: Option<&'b str>,
}

impl<'b> Writer<'b> {
    /// Creates a writer that appends to `buf` (which is not cleared).
    ///
    /// # Arguments
    ///
    /// * `buf`    - The buffer the XML is appended to.
    /// * `indent` - Whether to pretty-print, two spaces per level.
    ///
    /// # Returns
    ///
    /// The writer.
    pub fn new(buf: &'b mut Buffer, indent: bool) -> Self {
        Self {
            buf,
            scratch: String::with_capacity(64),
            depth: 0,
            open: false,
            last: Last::Nothing,
            indent,
            root_ns: None,
        }
    }

    /// Writes the XML declaration.
    pub fn declaration(&mut self) {
        self.buf
            .push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>");
        self.last = Last::End;
    }

    /// Declares `ns` as the default namespace on the next element written.
    pub fn set_root_namespace(&mut self, ns: &'b str) {
        self.root_ns = Some(ns);
    }

    /// Starts a new line indented to the current depth, when indenting
    /// and something has already been written.
    fn newline(&mut self) {
        if self.indent && self.last != Last::Nothing {
            self.buf.push(b'\n');
            for _ in 0..self.depth {
                self.buf.push_str("  ");
            }
        }
    }

    /// Ends the open start tag with `>`, if one is open.
    fn close_start(&mut self) {
        if self.open {
            self.buf.push(b'>');
            self.open = false;
        }
    }

    /// Writes the start of an element's start tag, which stays open for
    /// attributes until content or the end is written.  The first element
    /// written declares the namespace given to
    /// [`Writer::set_root_namespace`].
    ///
    /// # Arguments
    ///
    /// * `name` - The element's name.
    pub fn start(&mut self, name: &str) {
        self.close_start();
        self.newline();
        self.buf.push(b'<');
        self.buf.push_str(name);
        self.open = true;
        self.depth += 1;
        self.last = Last::Start;
        if let Some(ns) = self.root_ns.take() {
            self.attr_str("xmlns", ns);
        }
    }

    /// Writes an attribute into the open start tag, escaping its value.
    ///
    /// # Arguments
    ///
    /// * `name`  - The attribute's name.
    /// * `value` - Its value, unescaped.
    ///
    /// # Panics
    ///
    /// In debug builds, if no start tag is open.
    pub fn attr_str(&mut self, name: &str, value: &str) {
        debug_assert!(self.open, "attribute written outside a start tag");
        self.buf.push(b' ');
        self.buf.push_str(name);
        self.buf.push_str("=\"");
        escape_into(self.buf, value, true);
        self.buf.push(b'"');
    }

    /// Writes an attribute into the open start tag, its value in XML
    /// lexical form.
    ///
    /// # Arguments
    ///
    /// * `name`  - The attribute's name.
    /// * `value` - Its value.
    ///
    /// # Panics
    ///
    /// In debug builds, if no start tag is open.
    pub fn attr<V: Value>(&mut self, name: &str, value: &V) {
        let mut s = std::mem::take(&mut self.scratch);
        s.clear();
        value.fmt_xml(&mut s);
        self.attr_str(name, &s);
        self.scratch = s;
    }

    pub fn text_str(&mut self, value: &str) {
        self.close_start();
        escape_into(self.buf, value, false);
        self.last = Last::Text;
    }

    /// Writes a value, in XML lexical form, as text content.
    ///
    /// # Arguments
    ///
    /// * `value` - The value.
    pub fn text<V: Value>(&mut self, value: &V) {
        let mut s = std::mem::take(&mut self.scratch);
        s.clear();
        value.fmt_xml(&mut s);
        self.text_str(&s);
        self.scratch = s;
    }

    /// Ends the current element: closes an empty one with `/>`, otherwise
    /// writes its end tag.
    ///
    /// # Arguments
    ///
    /// * `name` - The element's name, as given to [`Writer::start`].
    ///
    /// # Panics
    ///
    /// In debug builds, if no element is open.
    pub fn end(&mut self, name: &str) {
        self.depth -= 1;
        if self.open {
            self.buf.push_str("/>");
            self.open = false;
        } else {
            if self.last == Last::End {
                self.newline();
            }
            self.buf.push_str("</");
            self.buf.push_str(name);
            self.buf.push(b'>');
        }
        self.last = Last::End;
    }

    /// Writes `<tag>value</tag>` for a scalar value.
    pub fn leaf<V: Value>(&mut self, tag: &str, value: &V) {
        self.start(tag);
        self.text(value);
        self.end(tag);
    }

    /// Writes a trailing newline when indenting.
    pub fn finish(&mut self) {
        if self.indent {
            self.buf.push(b'\n');
        }
    }
}

/// Appends `s` to `buf`, replacing `&`, `<`, `>` and carriage returns
/// with references and, in an attribute value, `"`, line feeds and tabs
/// too.
///
/// # Arguments
///
/// * `buf`  - The buffer appended to.
/// * `s`    - The text, unescaped.
/// * `attr` - Whether `s` is an attribute value.
fn escape_into(buf: &mut Buffer, s: &str, attr: bool) {
    let bytes = s.as_bytes();
    let mut start = 0;
    for (i, &b) in bytes.iter().enumerate() {
        let rep: &str = match b {
            b'&' => "&amp;",
            b'<' => "&lt;",
            b'>' => "&gt;",
            b'"' if attr => "&quot;",
            b'\n' if attr => "&#10;",
            b'\r' => "&#13;",
            b'\t' if attr => "&#9;",
            _ => continue,
        };
        buf.extend_from_slice(&bytes[start..i]);
        buf.push_str(rep);
        start = i + 1;
    }
    buf.extend_from_slice(&bytes[start..]);
}

// ---------------------------------------------------------------------------
// Positions
// ---------------------------------------------------------------------------

/// Where an element starts in the document it was read from: the byte
/// offset of its `<`, or nothing for one that wasn't read.
///
/// It is never compared: two elements that differ only in where they are
/// are equal, so a document read again, or built in code, compares equal
/// to the one it came from.
#[derive(Debug, Clone, Copy, Default)]
pub struct Pos(
    /// The offset plus one, or 0 for nothing.
    u32,
);

impl Pos {
    /// Gives where a start tag is.
    ///
    /// # Arguments
    ///
    /// * `tag` - The start tag.
    ///
    /// # Returns
    ///
    /// Its position; nothing past 4 GiB, which no document reaches.
    pub fn of(tag: &Tag<'_>) -> Pos {
        Pos(u32::try_from(tag.offset + 1).unwrap_or(0))
    }

    /// Gives the byte offset, if the element was read.
    ///
    /// # Returns
    ///
    /// The offset of its `<`, or `None`.
    pub fn offset(self) -> Option<usize> {
        self.0.checked_sub(1).map(|o| o as usize)
    }
}

impl PartialEq for Pos {
    fn eq(&self, _: &Pos) -> bool {
        true
    }
}

impl Eq for Pos {}

impl std::hash::Hash for Pos {
    /// Hashes nothing, as every position is equal to every other: hashing
    /// the offset would give equal elements different hashes.
    ///
    /// # Arguments
    ///
    /// * `_state` - The hasher, left as it is.
    fn hash<H: std::hash::Hasher>(&self, _state: &mut H) {}
}

/// Turns byte offsets in a document into lines and columns.
#[derive(Debug, Clone, Default)]
pub struct Lines {
    /// The offset at which each line starts, the first 0.
    starts: Vec<usize>,
}

impl Lines {
    /// Finds where each line of a document starts.
    ///
    /// # Arguments
    ///
    /// * `text` - The document.
    ///
    /// # Returns
    ///
    /// The table.
    pub fn new(text: &str) -> Lines {
        let mut starts = vec![0];
        starts.extend(
            text.bytes()
                .enumerate()
                .filter(|(_, b)| *b == b'\n')
                .map(|(i, _)| i + 1),
        );
        Lines { starts }
    }

    /// Gives the line and column of a byte offset, as the reader's errors
    /// give them.
    ///
    /// # Arguments
    ///
    /// * `offset` - The offset.
    ///
    /// # Returns
    ///
    /// The 1-based line and column; the column counts bytes.
    pub fn at(&self, offset: usize) -> (usize, usize) {
        let i = self.starts.partition_point(|&s| s <= offset) - 1;
        (i + 1, offset - self.starts[i] + 1)
    }
}

// ---------------------------------------------------------------------------
// Reader
// ---------------------------------------------------------------------------

/// A start tag.  Attributes are parsed lazily from the raw tag text.
#[derive(Debug, Clone, Copy)]
pub struct Tag<'a> {
    pub name: &'a str,
    raw_attrs: &'a str,
    pub empty: bool,
    offset: usize,
}

impl<'a> Tag<'a> {
    /// The element name without any namespace prefix.
    pub fn local_name(&self) -> &'a str {
        local_name(self.name)
    }

    /// The byte offset of the tag's `<` in the input, for
    /// [`Reader::error_at`].
    pub fn offset(&self) -> usize {
        self.offset
    }

    /// Iterates over `(name, raw value)` pairs.
    pub fn attrs(&self) -> Attrs<'a> {
        Attrs {
            rest: self.raw_attrs,
        }
    }

    /// Finds an attribute the tag gives more than once, which XML forbids.
    /// Names are compared as written, prefix and all.  The search stops at
    /// a malformed attribute, which reading the attributes reports.
    ///
    /// # Returns
    ///
    /// The first name given a second time, or `None` if none is.
    fn duplicate_attr(&self) -> Option<&'a str> {
        for (i, a) in self.attrs().enumerate() {
            let Ok((name, _)) = a else { return None };
            if self
                .attrs()
                .take(i)
                .any(|b| matches!(b, Ok((n, _)) if n == name))
            {
                return Some(name);
            }
        }
        None
    }
}

/// Whether `s` can be an element or attribute name: not empty, and
/// without whitespace or a character that marks up XML.
///
/// # Arguments
///
/// * `s` - The name as written.
///
/// # Returns
///
/// Whether it is acceptable.
fn is_name(s: &str) -> bool {
    !s.is_empty()
        && !s.bytes().any(|b| {
            b.is_ascii_whitespace()
                || matches!(b, b'<' | b'>' | b'=' | b'&' | b'"' | b'\'' | b'/')
        })
}

/// Whether XML allows the character `c` (the production Char).
///
/// # Arguments
///
/// * `c` - The character.
///
/// # Returns
///
/// Whether a document may hold it.
pub fn is_xml_char(c: char) -> bool {
    matches!(c as u32, 0x9 | 0xA | 0xD | 0x20..=0xD7FF | 0xE000..=0xFFFD
        | 0x10000..=0x10FFFF)
}

/// Finds the value of `name="..."` in an XML declaration.
///
/// # Arguments
///
/// * `decl` - The declaration's text, between `<?xml` and `?>`.
/// * `name` - The pseudo-attribute's name.
///
/// # Returns
///
/// The value, without its quotes, or `None` if it isn't there.
fn pseudo_attr<'s>(decl: &'s str, name: &str) -> Option<&'s str> {
    let i = decl.find(name)?;
    let rest = decl[i + name.len()..].trim_start();
    let rest = rest.strip_prefix('=')?.trim_start();
    let q = rest.chars().next()?;
    if q != '"' && q != '\'' {
        return None;
    }
    let rest = &rest[1..];
    rest.find(q).map(|j| &rest[..j])
}

fn local_name(name: &str) -> &str {
    name.rsplit_once(':').map_or(name, |(_, l)| l)
}

/// Iterator over the attributes of a [`Tag`].
pub struct Attrs<'a> {
    rest: &'a str,
}

impl<'a> Iterator for Attrs<'a> {
    type Item = Result<(&'a str, &'a str)>;

    fn next(&mut self) -> Option<Self::Item> {
        let s = self.rest.trim_start();
        if s.is_empty() {
            return None;
        }
        let Some(eq) = s.find('=') else {
            self.rest = "";
            return Some(Err(Error::new(format!("malformed attribute {s:?}"))));
        };
        let name = s[..eq].trim_end();
        if !is_name(name) {
            self.rest = "";
            return Some(Err(Error::new(format!(
                "malformed attribute name {name:?}"
            ))));
        }
        let after = s[eq + 1..].trim_start();
        let quote = match after.chars().next() {
            Some(q @ ('"' | '\'')) => q,
            _ => {
                self.rest = "";
                return Some(Err(Error::new(format!(
                    "unquoted attribute {name}"
                ))));
            }
        };
        let Some(close) = after[1..].find(quote) else {
            self.rest = "";
            return Some(Err(Error::new(format!(
                "unterminated attribute {name}"
            ))));
        };
        self.rest = &after[close + 2..];
        if self.rest.starts_with(|c: char| !c.is_ascii_whitespace()) {
            self.rest = "";
            return Some(Err(Error::new(format!(
                "no whitespace after attribute {name}"
            ))));
        }
        Some(Ok((name, &after[1..close + 1])))
    }
}

enum Token<'a> {
    Start(Tag<'a>),
    End(&'a str),
    Text(&'a str),
    CData(&'a str),
    Eof,
}

/// What [`Reader::next_event`] reads inside the root element.
#[derive(Debug, Clone)]
pub enum Event<'a> {
    /// A start tag; the element is open until its [`Event::End`].
    Start(Tag<'a>),
    /// The end of the innermost open element; an empty element's end
    /// follows its start at once.
    End,
    /// A run of character data: text with its references replaced, or a
    /// CDATA section's content as written.  Adjacent runs are separate
    /// events.
    Text(Cow<'a, str>),
}

/// Pull reader over a complete UTF-8 document held in memory.
pub struct Reader<'a> {
    /// The document's text.
    src: &'a str,
    /// Where the next token starts, in bytes from the start.
    pos: usize,
    /// The next token, with where it starts, if it has been read ahead.
    peeked: Option<(usize, Token<'a>)>,
    /// The names of the open elements, the innermost last.
    stack: Vec<&'a str>,
    /// Each child element opened within the open elements, as the depth
    /// of the stack it was opened at and its name, in document order:
    /// the children of an element go when it ends.
    children: Vec<(usize, &'a str)>,
    /// The name of the element opened last, which is the current one
    /// while an empty element's end is pending.
    last_opened: &'a str,
    /// Whether an empty element's end is still to be consumed.
    pending_end: bool,
    /// A buffer for text content, reused.
    text: String,
    /// The namespace prefixes the open elements bind, as the depth of the
    /// stack their element is at, the prefix and the namespace's raw
    /// value, in document order: an element's go when it ends.
    bindings: Vec<(usize, &'a str, &'a str)>,
}

impl<'a> Reader<'a> {
    /// Makes a reader over a whole document, skipping a byte order mark.
    ///
    /// # Arguments
    ///
    /// * `src` - The document's bytes.
    ///
    /// # Returns
    ///
    /// The reader, at the start of the document.
    ///
    /// # Errors
    ///
    /// Fails if `src` is not UTF-8.
    pub fn new(src: &'a [u8]) -> Result<Self> {
        let src = std::str::from_utf8(src)
            .map_err(|e| Error::new(format!("input is not UTF-8: {e}")))?;
        let src = src.strip_prefix('\u{feff}').unwrap_or(src);
        if let Some((i, c)) = src.char_indices().find(|&(_, c)| !is_xml_char(c))
        {
            let r = Self::over(src);
            return Err(r.error_at(
                i,
                format!("character U+{:04X} is not allowed in XML", c as u32),
            ));
        }
        Ok(Self::over(src))
    }

    /// Makes a reader over text already checked.
    ///
    /// # Arguments
    ///
    /// * `src` - The document's text.
    ///
    /// # Returns
    ///
    /// The reader, at the start of the text.
    fn over(src: &'a str) -> Self {
        Self {
            src,
            pos: 0,
            peeked: None,
            stack: Vec::with_capacity(32),
            children: Vec::with_capacity(64),
            last_opened: "",
            pending_end: false,
            text: String::with_capacity(256),
            bindings: Vec::with_capacity(8),
        }
    }

    /// Builds an error annotated with the line and column of `offset`.
    ///
    /// # Arguments
    ///
    /// * `offset`  - The byte offset in the input the error is at.
    /// * `message` - What is wrong.
    ///
    /// # Returns
    ///
    /// The error, with the 1-based line and column of `offset`.
    pub fn error_at(&self, offset: usize, message: impl Into<String>) -> Error {
        let before = &self.src[..offset.min(self.src.len())];
        let line = before.bytes().filter(|&b| b == b'\n').count() + 1;
        let column = before.len() - before.rfind('\n').map_or(0, |i| i + 1) + 1;
        Error {
            message: message.into(),
            line,
            column,
        }
    }

    fn error(&self, message: impl Into<String>) -> Error {
        let at = self.peeked.as_ref().map_or(self.pos, |(o, _)| *o);
        self.error_at(at, message)
    }

    /// Finds the end of a construct.
    ///
    /// # Arguments
    ///
    /// * `from` - The byte offset to search from.
    /// * `pat`  - The text that ends the construct.
    ///
    /// # Returns
    ///
    /// The offset just past the first `pat` at or after `from`.
    ///
    /// # Errors
    ///
    /// Fails if `pat` doesn't appear.
    fn skip_past(&mut self, from: usize, pat: &str) -> Result<usize> {
        match self.src[from..].find(pat) {
            Some(i) => Ok(from + i + pat.len()),
            None => Err(self.error_at(
                from,
                format!("unterminated construct, expected {pat:?}"),
            )),
        }
    }

    /// Checks a comment's text as XML 1.0 requires (production 15): it may
    /// not hold `--`, which XML keeps for the `-->` that ends it, nor end
    /// in `-`, which would make `--->`.
    ///
    /// # Arguments
    ///
    /// * `from` - The byte offset of its first character, past `<!--`.
    /// * `to`   - The byte offset of the `-->` that ends it.
    ///
    /// # Errors
    ///
    /// Fails at the first `--` it holds, or at a `-` it ends in.
    fn check_comment(&self, from: usize, to: usize) -> Result<()> {
        let text = &self.src[from..to];
        if let Some(i) = text.find("--") {
            return Err(self.error_at(
                from + i,
                "a comment holds \"--\", which XML allows only in the \
                 \"-->\" that ends it; take one of the dashes out, or put \
                 a space between them",
            ));
        }
        if text.ends_with('-') {
            return Err(self.error_at(
                to - 1,
                "a comment ends in \"-\", which makes \"--->\", and XML \
                 allows \"--\" only in the \"-->\" that ends it; put a \
                 space before the \"-->\"",
            ));
        }
        Ok(())
    }

    /// Reads the next token, skipping processing instructions, comments
    /// and DOCTYPE declarations.
    ///
    /// # Returns
    ///
    /// The token's byte offset and the token: a start tag, an end tag,
    /// raw text, a CDATA section, or `Eof` at the end of the input.
    ///
    /// # Errors
    ///
    /// Fails if a construct is unterminated or a start tag has no name.
    fn lex(&mut self) -> Result<(usize, Token<'a>)> {
        loop {
            let start = self.pos;
            let rest = &self.src[start..];
            if rest.is_empty() {
                return Ok((start, Token::Eof));
            }
            if !rest.starts_with('<') {
                let end = rest.find('<').map_or(self.src.len(), |i| start + i);
                self.pos = end;
                return Ok((start, Token::Text(&self.src[start..end])));
            }
            if rest.starts_with("<?") {
                self.pos = self.skip_past(start, "?>")?;
                if start == 0
                    && rest.starts_with("<?xml")
                    && rest[5..].starts_with(|c: char| c.is_ascii_whitespace())
                {
                    let decl = &self.src[5..self.pos - 2];
                    if let Some(enc) = pseudo_attr(decl, "encoding") {
                        let e = enc.to_ascii_lowercase();
                        if e != "utf-8" && e != "utf8" {
                            return Err(self.error_at(
                                start,
                                format!("encoding {enc} is not UTF-8"),
                            ));
                        }
                    }
                }
            } else if rest.starts_with("<!--") {
                let end = self.skip_past(start + 4, "-->")?;
                self.pos = end;
                self.check_comment(start + 4, end - 3)?;
            } else if rest.starts_with("<![CDATA[") {
                let end = self.skip_past(start, "]]>")?;
                self.pos = end;
                return Ok((
                    start,
                    Token::CData(&self.src[start + 9..end - 3]),
                ));
            } else if rest.starts_with("<!DOCTYPE") {
                // A DTD could define entities and defaults this reader
                // can't honour, so a document with one is refused.
                return Err(self.error_at(
                    start,
                    "documents with a DOCTYPE are not supported",
                ));
            } else if rest.starts_with("<!") {
                return Err(
                    self.error_at(start, "unexpected markup declaration")
                );
            } else if let Some(r) = rest.strip_prefix("</") {
                let close = r.find('>').ok_or_else(|| {
                    self.error_at(start, "unterminated end tag")
                })?;
                self.pos = start + 2 + close + 1;
                let name = r[..close].trim_end();
                if !is_name(name) {
                    return Err(self.error_at(start, "malformed end tag"));
                }
                return Ok((start, Token::End(name)));
            } else {
                // Start tag; '>' may appear inside quoted attribute values.
                let bytes = rest.as_bytes();
                let mut quote = 0u8;
                let mut close = None;
                for (i, &b) in bytes.iter().enumerate().skip(1) {
                    if quote != 0 {
                        if b == quote {
                            quote = 0;
                        }
                    } else if b == b'"' || b == b'\'' {
                        quote = b;
                    } else if b == b'>' {
                        close = Some(i);
                        break;
                    }
                }
                let close = close.ok_or_else(|| {
                    self.error_at(start, "unterminated start tag")
                })?;
                let mut inner = &rest[1..close];
                let empty = inner.ends_with('/');
                if empty {
                    inner = &inner[..inner.len() - 1];
                }
                let name_end = inner
                    .find(|c: char| c.is_ascii_whitespace())
                    .unwrap_or(inner.len());
                let name = &inner[..name_end];
                if name.is_empty() {
                    return Err(self.error_at(start, "missing element name"));
                }
                if !is_name(name) {
                    return Err(self.error_at(
                        start,
                        format!("malformed element name {name:?}"),
                    ));
                }
                let tag = Tag {
                    name,
                    raw_attrs: &inner[name_end..],
                    empty,
                    offset: start,
                };
                if let Some(dup) = tag.duplicate_attr() {
                    return Err(self.error_at(
                        start,
                        format!("duplicate attribute {dup:?} on <{name}>"),
                    ));
                }
                self.pos = start + close + 1;
                return Ok((start, Token::Start(tag)));
            }
        }
    }

    /// Looks at the next token without consuming it.
    ///
    /// # Returns
    ///
    /// The token, kept for the next read.
    ///
    /// # Errors
    ///
    /// Fails as [`Reader::lex`] does.
    fn peek_token(&mut self) -> Result<&Token<'a>> {
        if self.peeked.is_none() {
            let t = self.lex()?;
            self.peeked = Some(t);
        }
        Ok(&self.peeked.as_ref().unwrap().1)
    }

    fn take_token(&mut self) -> Result<Token<'a>> {
        self.peek_token()?;
        Ok(self.peeked.take().unwrap().1)
    }

    /// Reads up to and including the root start tag.
    ///
    /// # Returns
    ///
    /// The root's start tag.
    ///
    /// # Errors
    ///
    /// Fails if the input is malformed or anything but whitespace,
    /// comments, processing instructions and a DOCTYPE comes first.
    pub fn root(&mut self) -> Result<Tag<'a>> {
        loop {
            match self.take_token()? {
                Token::Text(t) if t.trim().is_empty() => {}
                Token::Start(tag) => {
                    self.opened(&tag);
                    return Ok(tag);
                }
                _ => return Err(self.error("expected the root element")),
            }
        }
    }

    /// Verifies that only whitespace and comments follow the root element.
    ///
    /// # Errors
    ///
    /// Fails if anything else follows the root element.
    pub fn finish(&mut self) -> Result<()> {
        loop {
            match self.take_token()? {
                Token::Eof => return Ok(()),
                Token::Text(t) if t.trim().is_empty() => {}
                _ => return Err(self.error("content after the root element")),
            }
        }
    }

    /// Records that a start tag was consumed: an empty element's end is
    /// pending, any other element is pushed on the stack of open ones.
    ///
    /// # Arguments
    ///
    /// * `tag` - The start tag.
    fn opened(&mut self, tag: &Tag<'a>) {
        self.children.push((self.stack.len(), tag.name));
        self.last_opened = tag.name;
        if tag.empty {
            self.pending_end = true;
        } else {
            self.stack.push(tag.name);
            let depth = self.stack.len();
            for (name, raw) in tag.attrs().flatten() {
                if let Some(prefix) = name.strip_prefix("xmlns:") {
                    self.bindings.push((depth, prefix, raw));
                }
            }
        }
    }

    /// Reads what comes next inside the root element, for a reader that
    /// walks a document itself rather than reading it into types.
    ///
    /// # Returns
    ///
    /// A start tag, the end of the innermost open element, or a run of
    /// character data.
    ///
    /// # Errors
    ///
    /// Fails on malformed input, a bad reference, an end tag that doesn't
    /// match, or the end of the input before the root element ends.
    pub fn next_event(&mut self) -> Result<Event<'a>> {
        if self.pending_end {
            self.pending_end = false;
            return Ok(Event::End);
        }
        let at = self.peeked.as_ref().map_or(self.pos, |(o, _)| *o);
        match self.peek_token()? {
            Token::Start(_) => {
                let Token::Start(tag) = self.take_token()? else {
                    unreachable!("the token peeked is a start tag")
                };
                self.opened(&tag);
                Ok(Event::Start(tag))
            }
            Token::End(_) => self.consume_end().map(|()| Event::End),
            Token::Text(t) => {
                let t = *t;
                self.peeked = None;
                unescape(t, false)
                    .map(Event::Text)
                    .map_err(|m| self.error_at(at, m))
            }
            Token::CData(t) => {
                let t = *t;
                self.peeked = None;
                Ok(Event::Text(Cow::Borrowed(t)))
            }
            Token::Eof => Err(self.error_at(at, "unexpected end of input")),
        }
    }

    /// Finds the local name of the next child element, skipping
    /// whitespace.
    ///
    /// # Returns
    ///
    /// The name, or `None` at the parent's end.
    ///
    /// # Errors
    ///
    /// Fails on malformed input, the end of the input, or text that isn't
    /// whitespace.
    pub fn peek_child(&mut self) -> Result<Option<&'a str>> {
        if self.pending_end {
            return Ok(None);
        }
        loop {
            match self.peek_token()? {
                Token::Start(tag) => return Ok(Some(local_name(tag.name))),
                Token::End(_) => return Ok(None),
                Token::Text(t) if t.trim().is_empty() => {
                    self.peeked = None;
                }
                Token::Eof => return Err(self.error("unexpected end of input")),
                _ => {
                    return Err(self.error("unexpected text in element content"))
                }
            }
        }
    }

    /// Consumes the next child start tag (after [`Reader::peek_child`]).
    ///
    /// # Returns
    ///
    /// The start tag.
    ///
    /// # Errors
    ///
    /// Fails if the next token is not a start tag.
    pub fn open(&mut self) -> Result<Tag<'a>> {
        match self.take_token()? {
            Token::Start(tag) => {
                self.opened(&tag);
                Ok(tag)
            }
            _ => Err(self.error("expected a start tag")),
        }
    }

    /// Consumes the end tag of the current element.
    ///
    /// # Errors
    ///
    /// Fails if a child element or text comes first, or the end tag
    /// doesn't match the element.
    pub fn close(&mut self) -> Result<()> {
        if self.pending_end {
            self.pending_end = false;
            return Ok(());
        }
        match self.peek_child()? {
            Some(name) => Err(self.unexpected(name)),
            None => self.consume_end(),
        }
    }

    /// Consumes an end tag and pops the element it closes.
    ///
    /// # Errors
    ///
    /// Fails if the next token is not an end tag or doesn't match the
    /// innermost open element.
    fn consume_end(&mut self) -> Result<()> {
        let at = self.peeked.as_ref().map_or(self.pos, |(o, _)| *o);
        match self.take_token()? {
            Token::End(name) => match self.stack.pop() {
                Some(open) if open == name => {
                    let depth = self.stack.len() + 1;
                    while self.children.last().is_some_and(|c| c.0 >= depth) {
                        self.children.pop();
                    }
                    while self.bindings.last().is_some_and(|b| b.0 >= depth) {
                        self.bindings.pop();
                    }
                    Ok(())
                }
                Some(open) => Err(self.error_at(
                    at,
                    format!("</{name}> does not match <{open}>"),
                )),
                None => Err(self.error_at(at, format!("unbalanced </{name}>"))),
            },
            _ => Err(self.error_at(at, "expected an end tag")),
        }
    }

    /// Reads the text content of the current element and its end tag.
    ///
    /// # Returns
    ///
    /// The text, references replaced and CDATA sections included;
    /// borrowed from the input when it is one piece needing no changes.
    ///
    /// # Errors
    ///
    /// Fails on a child element, a bad reference, the end of the input or
    /// a mismatched end tag.
    pub fn read_text(&mut self) -> Result<Cow<'a, str>> {
        if self.pending_end {
            self.pending_end = false;
            return Ok(Cow::Borrowed(""));
        }
        let mut single: Option<Cow<'a, str>> = None;
        let mut many = false;
        loop {
            let at = self.peeked.as_ref().map_or(self.pos, |(o, _)| *o);
            let piece = match self.peek_token()? {
                Token::Text(t) => {
                    unescape(t, false).map_err(|m| self.error_at(at, m))?
                }
                Token::CData(t) => Cow::Borrowed(*t),
                Token::End(_) => break,
                Token::Start(t) => {
                    let msg = format!(
                        "unexpected element <{}> in text content",
                        t.name
                    );
                    return Err(self.error_at(at, msg));
                }
                Token::Eof => {
                    return Err(self.error_at(at, "unexpected end of input"))
                }
            };
            self.peeked = None;
            match single.take() {
                None if !many => single = Some(piece),
                prev => {
                    if !many {
                        self.text.clear();
                        many = true;
                    }
                    if let Some(p) = prev {
                        self.text.push_str(&p);
                    }
                    self.text.push_str(&piece);
                }
            }
        }
        self.consume_end()?;
        Ok(if many {
            Cow::Owned(self.text.clone())
        } else {
            single.unwrap_or(Cow::Borrowed(""))
        })
    }

    /// Reads text content as a typed value.
    pub fn read_value<V: Value>(&mut self) -> Result<V> {
        let at = self.pos;
        let text = self.read_text()?;
        V::parse_xml(&text).map_err(|m| self.error_at(at, m))
    }

    /// Reads a child element holding a scalar value.
    ///
    /// # Returns
    ///
    /// The value.
    ///
    /// # Errors
    ///
    /// Fails if the next token is not a start tag, the element has an
    /// attribute other than a namespace declaration or a prefixed one,
    /// or its content is not a valid `V`.
    pub fn read_leaf<V: Value>(&mut self) -> Result<V> {
        let tag = self.open()?;
        if !tag.raw_attrs.trim().is_empty() {
            for a in tag.attrs() {
                let (k, _) = a?;
                self.unknown_attr(&tag, k)?;
            }
        }
        self.read_value()
    }

    /// Reads a child element holding a complex value.
    pub fn read_child<T: XmlElement>(&mut self) -> Result<T> {
        let tag = self.open()?;
        T::read_xml(self, &tag)
    }

    /// Parses an attribute's raw value.
    pub fn attr_value<V: Value>(
        &self,
        tag: &Tag<'a>,
        raw: &'a str,
    ) -> Result<V> {
        let s =
            unescape(raw, true).map_err(|m| self.error_at(tag.offset, m))?;
        V::parse_xml(&s).map_err(|m| self.error_at(tag.offset, m))
    }

    /// Gives the namespace a prefix is bound to on a start tag: by the
    /// tag itself, else by the nearest open element that binds it.
    ///
    /// # Arguments
    ///
    /// * `tag`    - The start tag.
    /// * `prefix` - The prefix, without its `:`.
    ///
    /// # Returns
    ///
    /// The namespace, its references replaced, or `None` if the prefix
    /// isn't bound.
    ///
    /// # Errors
    ///
    /// Fails if the namespace's value has a reference that isn't valid.
    fn namespace_of(
        &self,
        tag: &Tag<'a>,
        prefix: &str,
    ) -> Result<Option<Cow<'a, str>>> {
        let own = tag.attrs().flatten().find_map(|(name, raw)| {
            (name.strip_prefix("xmlns:") == Some(prefix)).then_some(raw)
        });
        let raw = own.or_else(|| {
            self.bindings
                .iter()
                .rev()
                .find(|b| b.1 == prefix)
                .map(|b| b.2)
        });
        raw.map(|raw| unescape(raw, true))
            .transpose()
            .map_err(|m| self.error_at(tag.offset, m))
    }

    /// Handles an attribute the schema does not declare.  Those XML and
    /// XML Schema allow on any element are accepted and ignored:
    /// namespace declarations (`xmlns` and `xmlns:` with a prefix), and
    /// `schemaLocation` and `noNamespaceSchemaLocation` in the XML Schema
    /// instance namespace, whatever prefix is bound to it.  The schema's
    /// one attribute with a prefix, `xml:base` on a SpaceSystem, is read
    /// where it is declared and never comes here; `xml:` always means
    /// the XML namespace.
    ///
    /// # Arguments
    ///
    /// * `tag`  - The start tag the attribute is on.
    /// * `name` - The attribute's name, prefix and all, as written.
    ///
    /// # Errors
    ///
    /// Fails for any other attribute, with or without a prefix, and for
    /// one whose prefix is bound to no namespace.
    pub fn unknown_attr(&self, tag: &Tag<'a>, name: &str) -> Result<()> {
        if name == "xmlns" || name.starts_with("xmlns:") {
            return Ok(());
        }
        let Some((prefix, local)) = name.split_once(':') else {
            return Err(self.error_at(
                tag.offset,
                format!("unexpected attribute {name:?} on <{}>", tag.name),
            ));
        };
        let bound = if prefix == "xml" {
            None
        } else {
            self.namespace_of(tag, prefix)?
        };
        let found = match &bound {
            Some(ns)
                if ns == XSI_NAMESPACE && XSI_ATTRIBUTES.contains(&local) =>
            {
                return Ok(());
            }
            Some(ns) => format!(", whose prefix {prefix} is bound to {ns:?}"),
            None if prefix == "xml" => String::new(),
            None => {
                return Err(self.error_at(
                    tag.offset,
                    format!(
                        "attribute {name:?} on <{}> has the prefix \
                         {prefix}, which no xmlns:{prefix} attribute on it \
                         or an element around it binds to a namespace: \
                         declare the namespace, or remove the attribute",
                        tag.name
                    ),
                ));
            }
        };
        Err(self.error_at(
            tag.offset,
            format!(
                "attribute {name:?} on <{}>{found}, which the XTCE schema \
                 doesn't allow: of the attributes with a namespace prefix, \
                 it allows only xml:base, on a SpaceSystem, and XML and XML \
                 Schema allow namespace declarations (xmlns, \
                 xmlns:prefix), and schemaLocation and \
                 noNamespaceSchemaLocation in the XML Schema instance \
                 namespace, {XSI_NAMESPACE}, with any prefix bound to it, \
                 on any element; remove the attribute",
                tag.name
            ),
        ))
    }

    /// Builds the error for a required attribute that is missing.
    ///
    /// # Arguments
    ///
    /// * `tag`  - The start tag that lacks it.
    /// * `name` - The attribute's name.
    ///
    /// # Returns
    ///
    /// The error, at the start tag's position.
    pub fn missing_attr(&self, tag: &Tag<'a>, name: &str) -> Error {
        self.error_at(
            tag.offset,
            format!("missing required attribute {name:?} on <{}>", tag.name),
        )
    }

    /// Gives the element whose content is being read.
    ///
    /// # Returns
    ///
    /// Its name, or "" before the root.
    fn current(&self) -> &'a str {
        if self.pending_end {
            self.last_opened
        } else {
            self.stack.last().copied().unwrap_or("")
        }
    }

    /// Builds the error for a child element where none may be.
    ///
    /// # Arguments
    ///
    /// * `name` - The child's name.
    ///
    /// # Returns
    ///
    /// The error, saying to merge it with an earlier one of its name in
    /// the same element, if there is one.
    fn unexpected(&self, name: &str) -> Error {
        let depth = self.stack.len();
        let again = self
            .children
            .iter()
            .rev()
            .take_while(|c| c.0 >= depth)
            .any(|c| c.0 == depth && c.1 == name);
        if again {
            return self.error(format!(
                "<{name}> appears more than once in <{}>, where XTCE \
                 allows one: merge them",
                self.current()
            ));
        }
        if name == "ArgumentList" && self.current() == "MetaCommandStep" {
            // The Element Description's example (660.1-G-2, 4.4.5.4.3)
            // gives a step's values so, which no schema allows
            // (contradictory 76).
            return self.error(
                "unexpected element <ArgumentList> in <MetaCommandStep>: \
                 that is the form of the Element Description's example \
                 (CCSDS 660.1-G-2, 4.4.5.4.3), which the XTCE schemas don't \
                 allow; give each value as <ArgumentAssignment \
                 argumentName=\"...\" argumentValue=\"...\"/> in an \
                 <ArgumentAssignmentList> instead",
            );
        }
        self.error(format!("unexpected element <{name}>"))
    }

    /// Builds the error for a missing or unexpected child element.
    ///
    /// # Arguments
    ///
    /// * `what` - The name of the element that was expected.
    ///
    /// # Returns
    ///
    /// The error, naming the element found instead, if any, or the error
    /// from reading the next token.
    pub fn expected(&mut self, what: &str) -> Error {
        let parent = self.current();
        match self.peek_child() {
            Ok(Some(found))
                if what == "Fixed"
                    && parent == "SizeInBits"
                    && matches!(found, "TerminationChar" | "LeadingSize") =>
            {
                self.error(format!(
                    "<SizeInBits> holding <{found}> is XTCE 1.1's form of a \
                     string whose size varies; XTCE 1.2 and 1.3 write it \
                     as <Variable maxSizeInBits=\"N\"> holding <{found}>, \
                     in place of <SizeInBits>, N being the most bits the \
                     string may take: rewrite it so"
                ))
            }
            Ok(Some(found)) => {
                self.error(format!("expected <{what}>, found <{found}>"))
            }
            Ok(None)
                if parent == "Variable"
                    && what == "LeadingSize|TerminationChar" =>
            {
                self.error(
                    "<Variable> in a string encoding needs <LeadingSize> or \
                     <TerminationChar> to indicate the string end; XTCE 1.2 \
                     allowed neither, XTCE 1.3 requires one",
                )
            }
            Ok(None) => self.error(format!("expected <{what}>")),
            Err(e) => e,
        }
    }

    /// Builds the error for too few occurrences of a repeated element.
    ///
    /// # Arguments
    ///
    /// * `what`  - The element's name, or its choices separated by `|`.
    /// * `min`   - The fewest there may be.
    /// * `found` - How many there are.
    ///
    /// # Returns
    ///
    /// The error; for an element with none, saying it is empty.
    pub fn too_few(&mut self, what: &str, min: usize, found: usize) -> Error {
        if found == 0 && min == 1 {
            let choices: Vec<&str> = what.split('|').collect();
            let need = match choices.as_slice() {
                [one] => format!("<{one}>"),
                // Too many to list: name what is empty instead.
                many if many.len() > 4 => "element".to_string(),
                [head @ .., last] => {
                    format!("<{}> or <{last}>", head.join(">, <"))
                }
                [] => "element".to_string(),
            };
            return self.error(format!(
                "<{}> is empty; XTCE requires at least one {need} in it: \
                 remove it or add one",
                self.current()
            ));
        }
        self.error(format!(
            "expected at least {min} <{what}> elements, found {found}"
        ))
    }
}

/// Replaces entity and character references and normalizes line endings.
/// In attribute values, literal whitespace characters become spaces.
///
/// # Arguments
///
/// * `raw`  - The text as written.
/// * `attr` - Whether it is an attribute value.
///
/// # Returns
///
/// The text; borrowed from `raw` when nothing needs replacing.
///
/// # Errors
///
/// A message if a reference is unterminated or unknown.
pub fn unescape(
    raw: &str,
    attr: bool,
) -> std::result::Result<Cow<'_, str>, String> {
    let needs = |b: u8| {
        b == b'&' || b == b'\r' || (attr && matches!(b, b'\n' | b'\t' | b'<'))
    };
    if !raw.bytes().any(needs) {
        return Ok(Cow::Borrowed(raw));
    }
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        match c {
            '&' => {
                let semi = raw[i..]
                    .find(';')
                    .ok_or_else(|| format!("unterminated entity in {raw:?}"))?;
                let ent = &raw[i + 1..i + semi];
                match ent {
                    "amp" => out.push('&'),
                    "lt" => out.push('<'),
                    "gt" => out.push('>'),
                    "quot" => out.push('"'),
                    "apos" => out.push('\''),
                    _ => {
                        let code = if let Some(h) = ent.strip_prefix("#x") {
                            u32::from_str_radix(h, 16).ok()
                        } else if let Some(d) = ent.strip_prefix('#') {
                            d.parse().ok()
                        } else {
                            None
                        };
                        let ch = code
                            .and_then(char::from_u32)
                            .filter(|&c| is_xml_char(c))
                            .ok_or_else(|| format!("unknown entity &{ent};"))?;
                        out.push(ch);
                    }
                }
                while chars.peek().is_some_and(|(j, _)| *j <= i + semi) {
                    chars.next();
                }
            }
            '\r' => {
                if chars.peek().is_some_and(|(_, n)| *n == '\n') {
                    chars.next();
                }
                out.push(if attr { ' ' } else { '\n' });
            }
            '\n' | '\t' if attr => out.push(' '),
            '<' if attr => {
                return Err(format!("'<' in the attribute value {raw:?}"))
            }
            _ => out.push(c),
        }
    }
    Ok(Cow::Owned(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unescapes_references() {
        assert_eq!(unescape("a&amp;b&#65;&#x42;", false).unwrap(), "a&bAB");
        assert_eq!(unescape("x\r\ny", false).unwrap(), "x\ny");
        assert_eq!(unescape("x\ny\tz", true).unwrap(), "x y z");
        assert!(unescape("&bogus;", false).is_err());
    }

    #[test]
    fn writer_escapes_and_indents() {
        let mut buf = Buffer::with_capacity(128);
        let mut w = Writer::new(&mut buf, true);
        w.start("A");
        w.attr_str("v", "1<\"2\"\n");
        w.leaf("B", &String::from("x&y"));
        w.start("C");
        w.end("C");
        w.end("A");
        assert_eq!(
            std::str::from_utf8(buf.as_bytes()).unwrap(),
            "<A v=\"1&lt;&quot;2&quot;&#10;\">\n  <B>x&amp;y</B>\n  <C/>\n</A>"
        );
    }

    /// Reads a whole document, its root and everything in it, as a
    /// document is read for its digest.
    ///
    /// # Arguments
    ///
    /// * `src` - The document.
    ///
    /// # Errors
    ///
    /// The first thing in it that is not well-formed.
    fn read_all(src: &[u8]) -> Result<()> {
        let mut r = Reader::new(src)?;
        r.root()?;
        // Elements whose end is still to come, the root's among them: an
        // empty element's end comes as an event too.
        let mut open = 1;
        while open > 0 {
            match r.next_event()? {
                Event::Start(_) => open += 1,
                Event::End => open -= 1,
                _ => {}
            }
        }
        r.finish()
    }

    /// A comment that holds `--`, or ends in `-`, is not XML (production
    /// 15), wherever it is: before the root, inside it, after it.
    #[test]
    fn a_malformed_comment_is_refused() {
        for (src, line, column) in [
            (&b"<!-- a -- b --><A/>"[..], 1, 8),
            (b"<A>\n  <!-- a -- b -->\n</A>", 2, 10),
            (b"<A><B/><!-- x---></A>", 1, 14),
            (b"<A/><!-- a -- b -->", 1, 12),
            (b"<A><!-- a ---></A>", 1, 11),
        ] {
            let e = read_all(src)
                .expect_err(std::str::from_utf8(src).expect("UTF-8"));
            let shown = std::str::from_utf8(src).expect("UTF-8");
            assert!(e.message.contains("comment"), "{shown}: {}", e.message);
            assert_eq!(
                (e.line, e.column),
                (line, column),
                "{shown}: {}",
                e.message
            );
        }
    }

    /// Dashes a comment may hold: one at a time, one first, and none.
    #[test]
    fn a_comment_with_single_dashes_is_read() {
        for src in [
            &b"<A><!-- a - b --></A>"[..],
            b"<A><!---a--></A>",
            b"<A><!----></A>",
            b"<A><!-- - - - --></A>",
            b"<A><!-- x--></A>",
        ] {
            read_all(src).unwrap_or_else(|e| {
                panic!("{}: {}", std::str::from_utf8(src).unwrap(), e.message)
            });
        }
    }

    #[test]
    fn reader_walks_children() {
        let src =
            b"<?xml version='1.0'?><!-- c --><x:A xmlns:x='u' a=\"1 &gt; 0\">\
                    <B>t<![CDATA[<raw>]]></B><C/></x:A>";
        let mut r = Reader::new(src).unwrap();
        let root = r.root().unwrap();
        assert_eq!(root.local_name(), "A");
        let attrs: Vec<_> = root.attrs().map(|a| a.unwrap()).collect();
        assert_eq!(attrs, vec![("xmlns:x", "u"), ("a", "1 &gt; 0")]);
        assert_eq!(r.peek_child().unwrap(), Some("B"));
        let b: String = r.read_leaf().unwrap();
        assert_eq!(b, "t<raw>");
        assert_eq!(r.peek_child().unwrap(), Some("C"));
        r.open().unwrap();
        r.close().unwrap();
        assert_eq!(r.peek_child().unwrap(), None);
        r.close().unwrap();
        r.finish().unwrap();
    }

    #[test]
    fn reader_refuses_a_repeated_attribute() {
        let src = b"<A>\n  <B a='1' b='2' a='3'/></A>";
        let mut r = Reader::new(src).unwrap();
        r.root().unwrap();
        let e = r.peek_child().unwrap_err();
        assert_eq!(e.message, "duplicate attribute \"a\" on <B>");
        assert_eq!(e.line, 2);
        // A prefix makes another name, as XML compares them.
        let mut r = Reader::new(b"<A x:a='1' a='2'/>").unwrap();
        assert!(r.root().is_ok());
    }

    /// Only the attributes with a prefix that XML and XML Schema allow on
    /// any element pass, an XML Schema instance one whatever prefix is
    /// bound to its namespace; any other one with a prefix is refused,
    /// naming it, as are one whose prefix is bound to another namespace
    /// or to none, and one without a prefix the schema doesn't declare.
    #[test]
    fn unknown_attributes_with_a_prefix_are_refused() {
        let src = b"<A xmlns:xsi='http://www.w3.org/2001/XMLSchema-instance' \
            xmlns:i='http://www.w3.org/2001/XMLSchema&#x2D;instance' \
            xmlns:o='urn:other'/>";
        let mut r = Reader::new(src).unwrap();
        let tag = r.root().unwrap();
        for ok in [
            "xmlns",
            "xmlns:xtce",
            "xsi:schemaLocation",
            "xsi:noNamespaceSchemaLocation",
            "i:schemaLocation",
            "i:noNamespaceSchemaLocation",
        ] {
            assert!(r.unknown_attr(&tag, ok).is_ok(), "{ok}");
        }
        for bad in [
            "xml:lang",
            "xml:base",
            "xsi:type",
            "xsi:nil",
            "o:schemaLocation",
            "o:bar",
        ] {
            let e = r.unknown_attr(&tag, bad).unwrap_err();
            assert!(
                e.message.starts_with(&format!("attribute {bad:?} on <A>")),
                "{}",
                e.message
            );
            assert!(
                e.message.contains("which the XTCE schema doesn't allow"),
                "{}",
                e.message
            );
        }
        let e = r.unknown_attr(&tag, "foo:bar").unwrap_err();
        assert!(
            e.message.contains("no xmlns:foo attribute"),
            "{}",
            e.message
        );
        let e = r.unknown_attr(&tag, "colour").unwrap_err();
        assert_eq!(e.message, "unexpected attribute \"colour\" on <A>");
        // xsi bound to another namespace is not XML Schema's.
        let src = b"<A xmlns:xsi='urn:other'/>";
        let mut r = Reader::new(src).unwrap();
        let tag = r.root().unwrap();
        let e = r.unknown_attr(&tag, "xsi:schemaLocation").unwrap_err();
        assert!(
            e.message.contains(r#"bound to "urn:other""#),
            "{}",
            e.message
        );
    }

    #[test]
    fn reader_refuses_what_xml_forbids() {
        let bad: [&[u8]; 7] = [
            b"<!DOCTYPE A><A/>",
            b"<?xml version='1.0' encoding='latin1'?><A/>",
            b"<A a='1'b='2'/>",
            b"<A a b='1'/>",
            b"<A>&#0;</A>",
            b"<A a='<'/>",
            b"<A>\x01</A>",
        ];
        for src in bad {
            let refused = Reader::new(src).and_then(|mut r| {
                let tag = r.root()?;
                tag.attrs().try_for_each(|a| {
                    let (_, v) = a?;
                    unescape(v, true).map(|_| ()).map_err(Error::new)
                })?;
                while !matches!(r.next_event()?, Event::End) {}
                r.finish()
            });
            assert!(refused.is_err(), "{:?}", std::str::from_utf8(src));
        }
    }

    #[test]
    fn events_walk_a_document() {
        let src = b"<A><B x='1'/>t<![CDATA[<c>]]></A>";
        let mut r = Reader::new(src).unwrap();
        r.root().unwrap();
        let mut seen = Vec::new();
        loop {
            match r.next_event().unwrap() {
                Event::Start(t) => seen.push(format!("<{}>", t.name)),
                Event::Text(t) => seen.push(t.into_owned()),
                Event::End if seen.last().is_some_and(|l| l == "<c>") => break,
                Event::End => seen.push("/".into()),
            }
        }
        assert_eq!(seen, ["<B>", "/", "t", "<c>"]);
        r.finish().unwrap();
    }
}
