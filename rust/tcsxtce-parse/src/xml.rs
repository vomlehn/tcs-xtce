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
    /// The document's text, whose characters the columns count.
    text: String,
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
        Lines {
            text: text.to_owned(),
            starts,
        }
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
    /// The 1-based line and column; the column counts characters.
    pub fn at(&self, offset: usize) -> (usize, usize) {
        let i = self.starts.partition_point(|&s| s <= offset) - 1;
        let line = &self.text[self.starts[i]..];
        let to = (offset - self.starts[i]).min(line.len());
        let column = line.char_indices().take_while(|&(j, _)| j < to).count();
        (i + 1, column + 1)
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

/// Says that a value is not one of those of an enumerated type of the
/// XTCE schema, listing those it allows.
///
/// # Arguments
///
/// * `found`   - The value, as written.
/// * `name`    - The type's name in the schema.
/// * `allowed` - The values the schema allows, in its order.
///
/// # Returns
///
/// The message.
pub fn not_one_of<'v>(
    found: &str,
    name: &str,
    allowed: impl IntoIterator<Item = &'v str>,
) -> String {
    let allowed: Vec<String> =
        allowed.into_iter().map(|v| format!("{v:?}")).collect();
    let list = match allowed.as_slice() {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    };
    format!(
        "{found:?} is not one of the values the XTCE 1.3 schema allows for \
         {name}, which are {list}; use one of them"
    )
}

/// The values of attributes that an XTCE document other than the 1.3
/// schema gives, and the schema refuses: the attribute's local name, the
/// value, and where it comes from, ordered by attribute and then value.
/// The integer encodings' other spellings have no reading (contradictory
/// 47): each would accept a document every XTCE schema refuses.
const DEPARTURES: [(&str, &str, &str); 9] = [
    (
        "consequenceLevel",
        "distress",
        "\"distress\" is one of the significance levels of the XTCE \
         specification's text (6.1.3.2.5), but not of the XTCE 1.3 schema \
         (contradictory 63 in xtce-issues)",
    ),
    (
        "consequenceLevel",
        "none",
        "\"none\" is one of the significance levels of the XTCE \
         specification's text (6.1.3.2.5), but not of the XTCE 1.3 schema \
         (contradictory 63 in xtce-issues)",
    ),
    (
        "consequenceLevel",
        "severe",
        "\"severe\" is one of the significance levels of the XTCE \
         specification's text (6.1.3.2.5), but not of the XTCE 1.3 schema \
         (contradictory 63 in xtce-issues)",
    ),
    (
        "consequenceLevel",
        "warning",
        "\"warning\" is one of the significance levels of the XTCE \
         specification's text (6.1.3.2.5), but not of the XTCE 1.3 schema \
         (contradictory 63 in xtce-issues)",
    ),
    (
        "consequenceLevel",
        "watch",
        "\"watch\" appears in the Green Book's example (CCSDS 660.1-G-2, \
         4.4.5.3.3.4, p. 4-172) and the XTCE specification's text \
         (6.1.3.2.5), but not in the XTCE 1.3 schema (contradictory 63 in \
         xtce-issues)",
    ),
    (
        "encoding",
        "onesCompliment",
        "\"onesCompliment\" is the XTCE 1.1 schema's spelling and the XTCE \
         specification's text's (6.1.2.1); the XTCE 1.3 schema's is \
         \"onesComplement\" (contradictory 47 in xtce-issues); tcs-xtcee \
         converts a document from XTCE 1.1",
    ),
    (
        "encoding",
        "signed",
        "\"signed\" appears in the Green Book's Table 4-18 (CCSDS \
         660.1-G-2, 4.3.2.5.3, p. 4-120), but in no XTCE schema; the \
         signed integer encodings are \"twosComplement\", \
         \"onesComplement\" and \"signMagnitude\" (contradictory 47 in \
         xtce-issues)",
    ),
    (
        "encoding",
        "signedMagnitude",
        "\"signedMagnitude\" appears in the Green Book's Tables 4-6 and 4-15 \
         (CCSDS 660.1-G-2, pp. 4-112 and 4-117), but in no XTCE schema; \
         every schema spells it \"signMagnitude\" (contradictory 47 in \
         xtce-issues)",
    ),
    (
        "encoding",
        "twosCompliment",
        "\"twosCompliment\" is the XTCE 1.1 schema's spelling and the XTCE \
         specification's text's (6.1.2.1); the XTCE 1.3 schema's is \
         \"twosComplement\" (contradictory 47 in xtce-issues); tcs-xtcee \
         converts a document from XTCE 1.1",
    ),
];

/// Finds where a value the schema refuses comes from, if an XTCE
/// document other than the schema gives it.
///
/// # Arguments
///
/// * `attr`  - The attribute's local name.
/// * `value` - The value the schema refuses.
///
/// # Returns
///
/// Where the value comes from, or `None`.
fn departure(attr: &str, value: &str) -> Option<&'static str> {
    DEPARTURES
        .iter()
        .find(|(a, v, _)| *a == attr && *v == value)
        .map(|(_, _, note)| *note)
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

// ---------------------------------------------------------------------------
// Decoding
// ---------------------------------------------------------------------------

/// The character encoding a document's bytes were found to be in, from
/// their first bytes as XML 1.0's Appendix F finds it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Encoding {
    /// UTF-8, with or without its byte order mark.
    Utf8,
    /// UTF-16 after a byte order mark, which gives the byte order.
    Utf16Marked {
        /// Whether the mark was FE FF, big endian, rather than FF FE.
        big: bool,
    },
    /// UTF-16 without a byte order mark, its byte order found from the
    /// `<?` the document starts with: UTF-16BE or UTF-16LE.
    Utf16Bare {
        /// Whether `<?` was 00 3C 00 3F, big endian, rather than
        /// 3C 00 3F 00.
        big: bool,
    },
}

impl Encoding {
    /// Says what the encoding is and how it was found, for messages.
    ///
    /// # Returns
    ///
    /// The description.
    fn describe(self) -> &'static str {
        match self {
            Encoding::Utf8 => {
                "UTF-8 (they start with no UTF-16 byte order mark)"
            }
            Encoding::Utf16Marked { big: true } => {
                "UTF-16 big endian (they start with the byte order mark \
                 FE FF)"
            }
            Encoding::Utf16Marked { big: false } => {
                "UTF-16 little endian (they start with the byte order mark \
                 FF FE)"
            }
            Encoding::Utf16Bare { big: true } => {
                "UTF-16 big endian without a byte order mark (they start \
                 00 3C 00 3F, \"<?\")"
            }
            Encoding::Utf16Bare { big: false } => {
                "UTF-16 little endian without a byte order mark (they \
                 start 3C 00 3F 00, \"<?\")"
            }
        }
    }

    /// Gives the name an encoding declaration gives the encoding.
    ///
    /// # Returns
    ///
    /// The name.
    fn name(self) -> &'static str {
        match self {
            Encoding::Utf8 => "UTF-8",
            Encoding::Utf16Marked { .. } => "UTF-16",
            Encoding::Utf16Bare { big: true } => "UTF-16BE",
            Encoding::Utf16Bare { big: false } => "UTF-16LE",
        }
    }

    /// Finds the encoding a name in an encoding declaration names, of
    /// those this reader reads; names are compared ignoring case, as XML
    /// 1.0 (section 4.3.3) says.
    ///
    /// # Arguments
    ///
    /// * `name` - The name, as the declaration gives it.
    ///
    /// # Returns
    ///
    /// The encoding, or `None` for one this reader doesn't read.
    fn named(name: &str) -> Option<Encoding> {
        let is = |n: &str| name.eq_ignore_ascii_case(n);
        if is("UTF-8") || is("UTF8") {
            Some(Encoding::Utf8)
        } else if is("UTF-16") {
            // The byte order is the mark's; this one stands for either.
            Some(Encoding::Utf16Marked { big: false })
        } else if is("UTF-16BE") {
            Some(Encoding::Utf16Bare { big: true })
        } else if is("UTF-16LE") {
            Some(Encoding::Utf16Bare { big: false })
        } else {
            None
        }
    }
}

/// A document's text, decoded from its bytes in the encoding they were
/// found to be in, which its XML declaration agrees with.
#[derive(Debug, Clone)]
pub struct Decoded<'a> {
    /// The text, without a byte order mark: borrowed from bytes of
    /// UTF-8, owned when decoded from UTF-16.
    text: Cow<'a, str>,
}

impl Decoded<'_> {
    /// Gives the document's text.
    ///
    /// # Returns
    ///
    /// The text, without a byte order mark.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Replaces the text with a version of it that keeps its XML
    /// declaration, such as one with its line ends normalized.
    ///
    /// # Arguments
    ///
    /// * `text` - The new text.
    ///
    /// # Returns
    ///
    /// The document with the new text.
    pub(crate) fn replaced(text: String) -> Decoded<'static> {
        Decoded {
            text: Cow::Owned(text),
        }
    }
}

/// Gives the 1-based line and column of a place in text, the column
/// counting characters.
///
/// # Arguments
///
/// * `text`   - The text.
/// * `offset` - The place, as a byte offset into `text`; one past its
///              end, or one inside a character, counts as the end, or
///              that character.
///
/// # Returns
///
/// The line and column.
fn line_column(text: &str, offset: usize) -> (usize, usize) {
    let mut end = offset.min(text.len());
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    let before = &text[..end];
    let line = before.bytes().filter(|&b| b == b'\n').count() + 1;
    let start = before.rfind('\n').map_or(0, |i| i + 1);
    (line, before[start..].chars().count() + 1)
}

/// Builds an error at a place in text.
///
/// # Arguments
///
/// * `text`    - The text.
/// * `offset`  - The place, as a byte offset into `text`.
/// * `message` - What is wrong.
///
/// # Returns
///
/// The error, with the line and column of the place.
fn error_in(text: &str, offset: usize, message: String) -> Error {
    let (line, column) = line_column(text, offset);
    Error {
        message,
        line,
        column,
    }
}

/// Finds the encoding of a document from its first bytes, as XML 1.0's
/// Appendix F does.
///
/// # Arguments
///
/// * `bytes` - The document's bytes.
///
/// # Returns
///
/// The encoding, and the bytes after any byte order mark.
///
/// # Errors
///
/// Fails if the first bytes are those of UTF-32 (UCS-4) or EBCDIC, which
/// this reader doesn't read.
fn detect(bytes: &[u8]) -> Result<(Encoding, &[u8])> {
    let first: &[&[u8]] = &[
        b"\x00\x00\xFE\xFF",
        b"\xFF\xFE\x00\x00",
        b"\x00\x00\x00\x3C",
        b"\x3C\x00\x00\x00",
        b"\x00\x00\x3C\x00",
        b"\x00\x3C\x00\x00",
    ];
    if first.iter().any(|f| bytes.starts_with(f)) {
        return Err(Error {
            message: "the document's first four bytes are those of UTF-32 \
                      (UCS-4), which tcs-xtce doesn't read: it reads UTF-8 \
                      and UTF-16, the two that XML 1.0 requires every reader \
                      to accept; convert the document to UTF-8"
                .into(),
            line: 1,
            column: 1,
        });
    }
    if bytes.starts_with(b"\x4C\x6F\xA7\x94") {
        return Err(Error {
            message: "the document's first four bytes are \"<?xm\" in \
                      EBCDIC, which tcs-xtce doesn't read: it reads UTF-8 \
                      and UTF-16, the two that XML 1.0 requires every reader \
                      to accept; convert the document to UTF-8"
                .into(),
            line: 1,
            column: 1,
        });
    }
    Ok(if let Some(rest) = bytes.strip_prefix(b"\xEF\xBB\xBF") {
        (Encoding::Utf8, rest)
    } else if let Some(rest) = bytes.strip_prefix(b"\xFE\xFF") {
        (Encoding::Utf16Marked { big: true }, rest)
    } else if let Some(rest) = bytes.strip_prefix(b"\xFF\xFE") {
        (Encoding::Utf16Marked { big: false }, rest)
    } else if bytes.starts_with(b"\x00\x3C\x00\x3F") {
        (Encoding::Utf16Bare { big: true }, bytes)
    } else if bytes.starts_with(b"\x3C\x00\x3F\x00") {
        (Encoding::Utf16Bare { big: false }, bytes)
    } else {
        (Encoding::Utf8, bytes)
    })
}

/// Decodes UTF-8, as far as it is valid.
///
/// # Arguments
///
/// * `body`    - The bytes, after any byte order mark.
/// * `skipped` - The bytes of the byte order mark before `body`.
///
/// # Returns
///
/// The text.
///
/// # Errors
///
/// The text up to the first byte that isn't UTF-8, and the error naming
/// that byte.
fn utf8(
    body: &[u8],
    skipped: usize,
) -> std::result::Result<&str, (&str, Error)> {
    std::str::from_utf8(body).map_err(|e| {
        let n = e.valid_up_to();
        // Valid up to n, by what from_utf8 found.
        let good = std::str::from_utf8(&body[..n]).unwrap_or("");
        let message = format!(
            "byte 0x{:02X}, at byte offset {} of the document, is not part \
             of a UTF-8 character; a document without a UTF-16 byte order \
             mark is read as UTF-8, so save it as UTF-8, or as UTF-16 with \
             a byte order mark",
            body[n],
            skipped + n
        );
        (good, error_in(good, n, message))
    })
}

/// Decodes UTF-16, as far as it is valid.
///
/// # Arguments
///
/// * `body`     - The bytes, after any byte order mark.
/// * `encoding` - The encoding they were found to be in, which is one
///                of UTF-16's.
/// * `skipped`  - The bytes of the byte order mark before `body`.
///
/// # Returns
///
/// The text.
///
/// # Errors
///
/// The text up to the first fault, and the error naming it: an unpaired
/// surrogate, or a last byte with no partner.
fn utf16(
    body: &[u8],
    encoding: Encoding,
    skipped: usize,
) -> std::result::Result<String, (String, Error)> {
    let big = matches!(
        encoding,
        Encoding::Utf16Marked { big: true } | Encoding::Utf16Bare { big: true }
    );
    let units = body.as_chunks::<2>().0.iter().map(|&u| {
        if big {
            u16::from_be_bytes(u)
        } else {
            u16::from_le_bytes(u)
        }
    });
    let mut text = String::with_capacity(body.len() / 2);
    let mut at = 0;
    for c in char::decode_utf16(units) {
        match c {
            Ok(c) => {
                text.push(c);
                at += c.len_utf16();
            }
            Err(e) => {
                let message = format!(
                    "the UTF-16 code unit 0x{:04X}, at byte offset {} of \
                     the document, is a surrogate without its partner: a \
                     high surrogate (D800 to DBFF) must be followed by a \
                     low one (DC00 to DFFF), and a low one must follow a \
                     high one; the document's bytes are {}, and are \
                     damaged or not UTF-16, so write the document again",
                    e.unpaired_surrogate(),
                    skipped + 2 * at,
                    encoding.describe()
                );
                let e = error_in(&text, text.len(), message);
                return Err((text, e));
            }
        }
    }
    if !body.len().is_multiple_of(2) {
        let message = format!(
            "the document's bytes are {}, which takes two bytes for each \
             code unit, but it has an odd number of bytes, {}: the last \
             byte has no partner, so the document is cut short or \
             damaged; write it again",
            encoding.describe(),
            skipped + body.len()
        );
        let e = error_in(&text, text.len(), message);
        return Err((text, e));
    }
    Ok(text)
}

/// Finds the encoding an XML declaration at the start of a document
/// names.
///
/// # Arguments
///
/// * `text` - The document's text, after any byte order mark.
///
/// # Returns
///
/// The name, as written, or `None` if the document doesn't start with a
/// whole XML declaration or the declaration names no encoding.
fn declared_encoding(text: &str) -> Option<&str> {
    let rest = text.strip_prefix("<?xml")?;
    if !rest.starts_with(|c: char| c.is_ascii_whitespace()) {
        return None;
    }
    let end = rest.find("?>")?;
    pseudo_attr(&rest[..end], "encoding")
}

/// Checks that the encoding a document's XML declaration names agrees
/// with the one its bytes were found to be in.
///
/// # Arguments
///
/// * `text`     - The document's text, after any byte order mark, or as
///                much of it as could be decoded.
/// * `encoding` - The encoding its bytes were found to be in.
///
/// # Errors
///
/// Fails if the declaration names an encoding this reader doesn't read,
/// or one that disagrees with `encoding`, or names none when the bytes
/// are UTF-16 without a byte order mark.
fn check_declaration(text: &str, encoding: Encoding) -> Result<()> {
    let Some(name) = declared_encoding(text) else {
        if let Encoding::Utf16Bare { .. } = encoding {
            return Err(error_in(
                text,
                0,
                format!(
                    "the document's bytes are {}, which XML 1.0 (Appendix F) \
                     reads only with an XML declaration naming the encoding, \
                     and there is none; start the document with <?xml \
                     version=\"1.0\" encoding=\"{}\"?>, or with a byte order \
                     mark",
                    encoding.describe(),
                    encoding.name()
                ),
            ));
        }
        return Ok(());
    };
    // name is a slice of text, so this is its offset there.
    let at = name.as_ptr() as usize - text.as_ptr() as usize;
    let Some(named) = Encoding::named(name) else {
        return Err(error_in(
            text,
            at,
            format!(
                "the XML declaration gives encoding=\"{name}\", which \
                 tcs-xtce doesn't read: it reads UTF-8 and UTF-16, the two \
                 that XML 1.0 requires every reader to accept; convert the \
                 document to UTF-8 (for example with iconv -f {name} -t \
                 UTF-8) and declare encoding=\"UTF-8\""
            ),
        ));
    };
    let agrees = match (named, encoding) {
        (Encoding::Utf16Marked { .. }, Encoding::Utf16Marked { .. }) => true,
        (n, e) => n == e,
    };
    if agrees {
        return Ok(());
    }
    let hint = match (named, encoding) {
        (Encoding::Utf16Marked { .. }, Encoding::Utf16Bare { big }) => {
            format!(
                "XML 1.0 (section 4.3.3) requires a document in UTF-16 to \
                 begin with a byte order mark; add the mark {}, or declare \
                 encoding=\"{}\"",
                if big { "FE FF" } else { "FF FE" },
                encoding.name()
            )
        }
        (Encoding::Utf16Bare { .. }, Encoding::Utf16Marked { .. }) => {
            format!(
                "{name} is UTF-16 without a byte order mark, and the \
                 document begins with one; declare encoding=\"UTF-16\", \
                 or remove the mark if its byte order is {name}'s"
            )
        }
        _ => format!(
            "make the two agree: declare encoding=\"{}\", or save the \
             document in {name}{}",
            encoding.name(),
            match named {
                Encoding::Utf16Marked { .. } => " with a byte order mark",
                _ => "",
            }
        ),
    };
    Err(error_in(
        text,
        at,
        format!(
            "the XML declaration gives encoding=\"{name}\", but the \
             document's bytes are {}; {hint}",
            encoding.describe()
        ),
    ))
}

/// Decodes a document's bytes, as XML 1.0 (section 4.3.3 and Appendix F)
/// requires every reader to: UTF-8, or UTF-16 after a byte order mark,
/// or UTF-16 without one when the document starts with `<?xml` and its
/// XML declaration names UTF-16BE or UTF-16LE.  The encoding an XML
/// declaration names must agree with the bytes.
///
/// # Arguments
///
/// * `bytes` - The document's bytes.
///
/// # Returns
///
/// The document's text.
///
/// # Errors
///
/// Fails if the bytes are in neither UTF-8 nor UTF-16, if they are not
/// valid in the encoding they were found to be in (a byte that isn't
/// UTF-8, an unpaired UTF-16 surrogate, an odd number of bytes in
/// UTF-16), or if the XML declaration names another encoding, or none
/// when the bytes are UTF-16 without a byte order mark.
pub fn decode(bytes: &[u8]) -> Result<Decoded<'_>> {
    let (encoding, body) = detect(bytes)?;
    let skipped = bytes.len() - body.len();
    let text = match encoding {
        Encoding::Utf8 => utf8(body, skipped)
            .map(Cow::Borrowed)
            .map_err(|(t, e)| (Cow::Borrowed(t), e)),
        _ => utf16(body, encoding, skipped)
            .map(Cow::Owned)
            .map_err(|(t, e)| (Cow::Owned(t), e)),
    };
    match text {
        Ok(text) => {
            check_declaration(&text, encoding)?;
            Ok(Decoded { text })
        }
        Err((text, e)) => {
            // A declaration that names another encoding explains a fault
            // in decoding, so it is reported first.
            check_declaration(&text, encoding)?;
            Err(e)
        }
    }
}

/// Gives the bytes of a document already decoded to text, such as a
/// Python `str`, encoded as its XML declaration names, so that
/// [`decode`] finds the declaration agrees: UTF-16 after a little-endian
/// byte order mark, UTF-16BE or UTF-16LE without one, and UTF-8
/// otherwise, which [`decode`] refuses if the declaration names an
/// encoding it doesn't read.
///
/// # Arguments
///
/// * `text` - The document's text.
///
/// # Returns
///
/// The bytes.
pub fn declared_bytes(text: &str) -> Cow<'_, [u8]> {
    let bare = text.strip_prefix('\u{feff}').unwrap_or(text);
    let named = declared_encoding(bare).and_then(Encoding::named);
    let (mark, big): (&[u8], bool) = match named {
        Some(Encoding::Utf16Marked { .. }) => (b"\xFF\xFE", false),
        Some(Encoding::Utf16Bare { big }) => (b"", big),
        _ => return Cow::Borrowed(text.as_bytes()),
    };
    let mut out = Vec::with_capacity(mark.len() + 2 * bare.len());
    out.extend_from_slice(mark);
    for u in bare.encode_utf16() {
        out.extend_from_slice(&if big {
            u.to_be_bytes()
        } else {
            u.to_le_bytes()
        });
    }
    Cow::Owned(out)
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
#[non_exhaustive]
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

/// Pull reader over a complete document held in memory, as [`decode`]
/// gives its text.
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
    /// Whether a finite number too large for a double is read as an
    /// infinity of its sign, as `--resolve-open double-overflow:infinity`
    /// asks (undefined 99), rather than refused.
    overflow_to_infinity: bool,
    /// Whether a root element in an earlier XTCE version's namespace is
    /// read, by its elements' names alone, as `--match-implementation
    /// element-namespace:yamcs` asks, rather than refused.
    earlier_by_name: bool,
    /// Whether a reference of `ExpandedNameReferenceWithPathType` may have
    /// an index or a member after a name of one character, as
    /// `--resolve-open path-short-name:any-name` asks (contradictory 89),
    /// rather than refused.
    short_name_any: bool,
}

impl<'a> Reader<'a> {
    /// Makes a reader over a whole document.
    ///
    /// # Arguments
    ///
    /// * `doc` - The document's text, as [`decode`] gives it.
    ///
    /// # Returns
    ///
    /// The reader, at the start of the document.
    ///
    /// # Errors
    ///
    /// Fails if the text holds a character XML doesn't allow.
    pub fn new(doc: &'a Decoded<'_>) -> Result<Self> {
        let src: &'a str = &doc.text;
        if let Some((i, c)) = src.char_indices().find(|&(_, c)| !is_xml_char(c))
        {
            let r = Self::over(src);
            // A NUL is most often UTF-16 read as UTF-8.
            let hint = if c == '\0' {
                "; a document in UTF-16 must start with a byte order mark, \
                 or with an XML declaration that names its encoding"
            } else {
                ""
            };
            return Err(r.error_at(
                i,
                format!(
                    "character U+{:04X} is not allowed in XML{hint}",
                    c as u32
                ),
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
            overflow_to_infinity: false,
            earlier_by_name: false,
            short_name_any: false,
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
    /// The error, with the 1-based line and column of `offset`, the
    /// column counting characters.
    pub fn error_at(&self, offset: usize, message: impl Into<String>) -> Error {
        error_in(self.src, offset, message.into())
    }

    /// Gives how far the reader has read: where the next token starts,
    /// just past the end of the element whose [`Event::End`] it gave
    /// last, for instance.
    ///
    /// # Returns
    ///
    /// The byte offset.
    pub fn reached(&self) -> usize {
        self.peeked.as_ref().map_or(self.pos, |(o, _)| *o)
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
                // decode checked the XML declaration's encoding.
                self.pos = self.skip_past(start, "?>")?;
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
                    // This library reads XTCE 1.3 alone; an earlier
                    // version's document is read by the tcs-xtce command.
                    if !self.earlier_by_name {
                        if let Some(m) = crate::namespace::earlier(&tag) {
                            return Err(self.error_at(tag.offset(), m));
                        }
                    }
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

    /// Says how a finite number too large for a double is read, as
    /// `--resolve-open double-overflow` does (undefined 99): refused, the
    /// default, or as an infinity of its sign; and how a reference with an
    /// index or a member after a name of one character is, as
    /// `--resolve-open path-short-name` does (contradictory 89): refused,
    /// the default, or taken.
    ///
    /// # Arguments
    ///
    /// * `resolve` - The resolutions of what XTCE leaves open.
    pub fn resolve_open(&mut self, resolve: &crate::resolve::Resolutions) {
        self.overflow_to_infinity = resolve.is("double-overflow", "infinity");
        self.earlier_by_name = resolve.departs("element-namespace").is_some();
        self.short_name_any = resolve.is("path-short-name", "any-name");
    }

    /// Reads a root element in an earlier XTCE version's namespace, which
    /// [`Reader::root`] otherwise refuses, for a caller that reports it
    /// itself.
    pub(crate) fn allow_earlier(&mut self) {
        self.earlier_by_name = true;
    }

    /// Refuses a value that is an infinity only because its text is a
    /// finite number too large for a double, unless
    /// `--resolve-open double-overflow:infinity` reads it so.
    ///
    /// # Arguments
    ///
    /// * `value`  - The value read.
    /// * `text`   - The text it was read from.
    /// * `where_` - Gives what holds it, for the message, only when it is
    ///              refused.
    /// * `at`     - Where it is, in bytes from the start.
    ///
    /// # Returns
    ///
    /// The value.
    ///
    /// # Errors
    ///
    /// Fails, under `double-overflow:reject`, the default, if the value
    /// overflowed, naming it, where it is and the resolution that reads
    /// it.
    fn not_overflowed<V: Value>(
        &self,
        value: V,
        text: &str,
        where_: impl FnOnce() -> String,
        at: usize,
    ) -> Result<V> {
        if self.overflow_to_infinity || !value.overflowed(text) {
            return Ok(value);
        }
        Err(self.error_at(at, crate::resolve::double_overflow(&where_(), text)))
    }

    /// Reads text content as a typed value.
    ///
    /// # Returns
    ///
    /// The value.
    ///
    /// # Errors
    ///
    /// Fails if the content isn't a valid `V`, or is a number too large
    /// for a double, unless `double-overflow:infinity` reads it.
    pub fn read_value<V: Value>(&mut self) -> Result<V> {
        let at = self.pos;
        let elem = self.last_opened;
        let text = self.read_text()?;
        let v = V::parse_xml(&text).map_err(|m| self.error_at(at, m))?;
        self.not_overflowed(v, &text, || format!("content of <{elem}>"), at)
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
        self.open_leaf()?;
        self.read_value()
    }

    /// Reads a child element holding a name reference, one of the
    /// schema's `NameReference...Type`s, refusing one that holds white
    /// space.
    ///
    /// # Returns
    ///
    /// The reference.
    ///
    /// # Errors
    ///
    /// Fails as [`Reader::read_leaf`] does, and if the reference holds
    /// white space, which no name reference may hold.
    pub fn read_reference_leaf(&mut self) -> Result<String> {
        let tag = self.open_leaf()?;
        let v: String = self.read_value()?;
        if has_xml_space(&v) {
            let what = format!("<{}>", tag.name);
            let m = reference_with_space(&what, &v);
            return Err(self.error_at(tag.offset, m));
        }
        Ok(v)
    }

    /// Opens a child element holding a scalar value, refusing any
    /// attribute on it.
    ///
    /// # Returns
    ///
    /// Its start tag.
    ///
    /// # Errors
    ///
    /// Fails if the next token is not a start tag, or the element has an
    /// attribute other than a namespace declaration or a prefixed one.
    fn open_leaf(&mut self) -> Result<Tag<'a>> {
        let tag = self.open()?;
        if !tag.raw_attrs.trim().is_empty() {
            for a in tag.attrs() {
                let (k, _) = a?;
                self.unknown_attr(&tag, k)?;
            }
        }
        Ok(tag)
    }

    /// Reads a child element holding a complex value.
    pub fn read_child<T: XmlElement>(&mut self) -> Result<T> {
        let tag = self.open()?;
        T::read_xml(self, &tag)
    }

    /// Parses an attribute's raw value.
    ///
    /// # Arguments
    ///
    /// * `tag`  - The start tag the attribute is on.
    /// * `name` - The attribute's name, as written.
    /// * `raw`  - Its value, as written, between its quotes.
    ///
    /// # Returns
    ///
    /// The value.
    ///
    /// # Errors
    ///
    /// Fails, at the start tag, naming the attribute and the element, if
    /// the value holds a malformed reference or isn't a valid `V`; for a
    /// value that an XTCE document other than the schema gives, the
    /// message says where it comes from; and if the value is a number too
    /// large for a double, unless `double-overflow:infinity` reads it.
    pub fn attr_value<V: Value>(
        &self,
        tag: &Tag<'a>,
        name: &str,
        raw: &'a str,
    ) -> Result<V> {
        let on = |m: String, note: Option<&str>| {
            let note = note.map_or(String::new(), |n| format!(". {n}"));
            self.error_at(
                tag.offset,
                format!("attribute {name} on <{}>: {m}{note}", tag.name),
            )
        };
        let s = unescape(raw, true).map_err(|m| on(m, None))?;
        let v = V::parse_xml(&s)
            .map_err(|m| on(m, departure(local_name(name), &s)))?;
        let where_ = || format!("attribute {name} on <{}>", tag.name);
        self.not_overflowed(v, &s, where_, tag.offset)
    }

    /// Parses an attribute holding a reference of XTCE 1.3's
    /// `ExpandedNameReferenceWithPathType`: refuses one holding white
    /// space as [`Reader::attr_reference`] does, then one that no reading
    /// of the type allows, and one with an index or a member after a name
    /// of one character unless `--resolve-open path-short-name:any-name`
    /// takes it (contradictory 89), and one with a name directly after an
    /// index, as in `ab[1]c`, which the type's pattern allows and nothing
    /// gives a meaning, under every reading (undefined 143). One holding a
    /// `:` is left to `--resolve-open alias-refs`; see
    /// [`crate::path_reference`].
    ///
    /// # Arguments
    ///
    /// * `tag`  - The start tag the attribute is on.
    /// * `name` - The attribute's name, as written.
    /// * `raw`  - Its value, as written, between its quotes.
    ///
    /// # Returns
    ///
    /// The reference.
    ///
    /// # Errors
    ///
    /// Fails as [`Reader::attr_reference`] does; at the start tag, if no
    /// reading allows the reference, saying what a reference is; and,
    /// under `path-short-name:reject`, the default, if its name before an
    /// index or a member is one character, naming the resolution that
    /// takes it; and, under every reading, if a name follows an index
    /// directly, saying to put a `.` before a member's name.
    pub fn attr_path_reference(
        &self,
        tag: &Tag<'a>,
        name: &str,
        raw: &'a str,
    ) -> Result<String> {
        use crate::path_reference::{self as pr, Form};
        let v = self.attr_reference(tag, name, raw)?;
        let where_ = || format!("attribute {name} on <{}>", tag.name);
        match pr::form(&v) {
            Form::Valid | Form::Alias => Ok(v),
            Form::NameAfterIndex { at } => Err(self.error_at(
                tag.offset,
                format!(
                    "{}: {}",
                    where_(),
                    pr::name_after_index_message(&v, at)
                ),
            )),
            Form::ShortName { .. } if self.short_name_any => Ok(v),
            Form::ShortName { name: one } => Err(self.error_at(
                tag.offset,
                crate::resolve::rejection(
                    "path-short-name",
                    &where_(),
                    &pr::short_name_message(&v, one),
                ),
            )),
            Form::Invalid => Err(self.error_at(
                tag.offset,
                format!("{}: {}", where_(), pr::invalid_message(&v)),
            )),
        }
    }

    /// Reads an attribute holding a name reference, one of the schema's
    /// `NameReference...Type`s, refusing one that holds white space.
    /// One of `ExpandedNameReferenceWithPathType` is read through
    /// [`Reader::attr_path_reference`], which calls this first.
    ///
    /// # Arguments
    ///
    /// * `tag`  - The start tag the attribute is on.
    /// * `name` - The attribute's name, as written.
    /// * `raw`  - Its value, as written, between its quotes.
    ///
    /// # Returns
    ///
    /// The reference.
    ///
    /// # Errors
    ///
    /// Fails as [`Reader::attr_value`] does, and, at the attribute, if
    /// the reference holds white space, which no name reference may hold.
    pub fn attr_reference(
        &self,
        tag: &Tag<'a>,
        name: &str,
        raw: &'a str,
    ) -> Result<String> {
        let v: String = self.attr_value(tag, name, raw)?;
        if has_xml_space(&v) {
            let what = format!("attribute {name} on <{}>", tag.name);
            let m = reference_with_space(&what, raw);
            return Err(self.error_at(self.offset_of(name, tag.offset), m));
        }
        Ok(v)
    }

    /// Gives where a slice of the input starts.
    ///
    /// # Arguments
    ///
    /// * `part`     - The slice.
    /// * `fallback` - The offset to give if `part` isn't in the input.
    ///
    /// # Returns
    ///
    /// The byte offset of `part` in the input, or `fallback`.
    fn offset_of(&self, part: &str, fallback: usize) -> usize {
        let start = self.src.as_ptr() as usize;
        let at = part.as_ptr() as usize;
        if at >= start && at + part.len() <= start + self.src.len() {
            at - start
        } else {
            fallback
        }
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
    /// The error: if another child element follows, saying it isn't one
    /// XTCE allows there; for an element with none, saying it is empty;
    /// or the error from reading the next token.
    pub fn too_few(&mut self, what: &str, min: usize, found: usize) -> Error {
        let choices: Vec<&str> = what.split('|').collect();
        let listed = match choices.as_slice() {
            [one] => format!("<{one}>"),
            [head @ .., last] => {
                format!("<{}> or <{last}>", head.join(">, <"))
            }
            [] => "element".to_string(),
        };
        match self.peek_child() {
            Ok(Some(local)) => {
                // The child's start tag is peeked: name it as written.
                let other = match self.peek_token() {
                    Ok(Token::Start(t)) => t.name,
                    _ => local,
                };
                let parent = self.current();
                let one = if choices.len() == 1 { "it" } else { "one" };
                return self.error(format!(
                    "unexpected element <{other}> in <{parent}>, where XTCE \
                     requires {listed}: give {one} there, or remove \
                     <{other}> if it doesn't belong in <{parent}>"
                ));
            }
            Ok(None) => {}
            Err(e) => return e,
        }
        if found == 0 && min == 1 {
            let need = if choices.len() > 4 {
                // Too many to list: name what is empty instead.
                "element".to_string()
            } else {
                listed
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

/// Tells whether text holds a character that XML Schema's
/// `xs:normalizedString` counts as white space: a space, a tab, a line
/// feed or a carriage return.
///
/// # Arguments
///
/// * `s` - The text.
///
/// # Returns
///
/// Whether it holds one.
fn has_xml_space(s: &str) -> bool {
    s.contains([' ', '\t', '\n', '\r'])
}

/// Says that a name reference holds white space, and how to put it
/// right.
///
/// XTCE 1.3's schema gives each of its name reference types a pattern
/// none of whose parts matches a space or a tab, on an
/// `xs:normalizedString`, which turns a tab or a line break into a space
/// first; so no reference holding white space is valid.
///
/// # Arguments
///
/// * `what`    - What holds the reference, such as `attribute
///               parameterRef on <ParameterRefEntry>`.
/// * `written` - The reference, as written.
///
/// # Returns
///
/// The message, without where the reference is.
fn reference_with_space(what: &str, written: &str) -> String {
    format!(
        "{what}: the reference {} holds white space (a space, a tab or a \
         line break), which XTCE 1.3 allows in no reference: a reference is \
         the name of an item, perhaps with a path of SpaceSystem names \
         before it, and no name holds white space; remove the white space",
        crate::pyfmt::repr(written)
    )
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
        let text = decode(src)?;
        let mut r = Reader::new(&text)?;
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
        let text = decode(src).unwrap();
        let mut r = Reader::new(&text).unwrap();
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
        let text = decode(src).unwrap();
        let mut r = Reader::new(&text).unwrap();
        r.root().unwrap();
        let e = r.peek_child().unwrap_err();
        assert_eq!(e.message, "duplicate attribute \"a\" on <B>");
        assert_eq!(e.line, 2);
        // A prefix makes another name, as XML compares them.
        let text = decode(b"<A x:a='1' a='2'/>").unwrap();
        let mut r = Reader::new(&text).unwrap();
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
        let text = decode(src).unwrap();
        let mut r = Reader::new(&text).unwrap();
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
        let text = decode(src).unwrap();
        let mut r = Reader::new(&text).unwrap();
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
            let refused = decode(src).and_then(|text| {
                let mut r = Reader::new(&text)?;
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
        let text = decode(src).unwrap();
        let mut r = Reader::new(&text).unwrap();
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
