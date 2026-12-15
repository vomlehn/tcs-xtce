//! An MD5 digest of what an XTCE document means.
//!
//! Two programs that exchange packets were built from the same packet
//! definitions if their XTCE documents have the same digest, so each can
//! send the other its digest and compare, rather than describing the data
//! in every message.  Python's `tcsxtce_parse.digest` is this module,
//! through an extension module, and so is C and C++'s, through
//! `libtcsxtce-parse`.
//!
//! The digest covers the document's elements, attributes and text, but
//! not what leaves its meaning the same: comments and processing
//! instructions, whitespace between elements and at the start and end of
//! text, the order of attributes, the namespace prefixes used, and the
//! order of the children of elements that hold unordered collections
//! ([`UNORDERED`]), such as the parameters of a `ParameterSet`.
//!
//! The document is read as XML 1.0 in UTF-8 or UTF-16, as
//! [`decode`](crate::xml::decode) reads it, and gives the same digest in
//! either.  It is an error for it to be malformed, to declare another
//! encoding, to have a DOCTYPE, to have a root element other than
//! `SpaceSystem`, or to have an element of XInclude's namespace, as the
//! digest of a document as written wouldn't cover what it includes; a
//! document whose includes are put in place first (by
//! [`Document::read_at`](crate::Document::read_at)) has none.
//! Computing the digest allocates memory, so do it at start-up, not in
//! code that must not allocate.  It is the MD5 digest
//! of this encoding of the root element ([`encoding`]):
//!
//! * an element is `E` followed by three fields: its name, its attributes
//!   and its content;
//! * a field is the number of bytes in it, in decimal, a colon, and the
//!   bytes;
//! * a name is `{namespace}local` for a name in a namespace, otherwise
//!   `local`, in UTF-8; namespace declarations are not attributes;
//! * the attributes are each attribute's name then its value, as fields,
//!   in order of name (by their UTF-8 bytes);
//! * the content is the encodings of the child elements and of the text
//!   around them, in document order, or sorted by their bytes when the
//!   element's local name is in [`UNORDERED`];
//! * the text between two child elements (or before the first or after
//!   the last), with references and CDATA sections expanded and comments
//!   and processing instructions left out, has spaces, tabs, carriage
//!   returns and line feeds trimmed from both ends; if anything is left it
//!   is encoded as `T` followed by it as a field.
//!
//! As XML requires, line ends are normalized to line feeds before
//! anything else, and tabs and line feeds in attribute values become
//! spaces.
//!
//! A mission whose definitions are split across several documents has one
//! digest for the set ([`digest_set`], [`digest_files`]): the MD5 digest of
//! the documents' encodings, sorted by their bytes and concatenated.  It
//! doesn't depend on the order the documents are given in, and the digest
//! of a set of one document is that document's digest.

use std::collections::HashMap;
use std::path::Path;

use crate::xml::{unescape, Event, Reader, Tag};
use tcsxtce::error::{Error, Result};

/// Elements whose children may appear in any order without changing what
/// the document means.  Every runtime has the same list.
pub const UNORDERED: &[&str] = &[
    // A SpaceSystem's nested SpaceSystems.
    "SpaceSystem",
    // Sets.
    "AlgorithmSet",
    "AliasSet",
    "AncillaryDataSet",
    "ArgumentTypeSet",
    "AuthorSet",
    "CommandContainerSet",
    "ContainerRefSet",
    "ContainerSet",
    "ExternalAlgorithmSet",
    "HistorySet",
    "MessageRefSet",
    "MessageSet",
    "MetaCommandSet",
    "NoteSet",
    "ParameterSet",
    "ParameterTypeSet",
    "ParametersToSuspendAlarmsOnSet",
    "RateInStreamSet",
    "ServiceSet",
    "StreamSet",
    "TriggerSet",
    "UnitSet",
    "ValidRangeSet",
    "VerifierSet",
    // Lists whose items combine without regard to order.
    "ANDedConditions",
    "ArgumentAssignmentList",
    "ComparisonList",
    "EnumerationAlarmList",
    "EnumerationList",
    "ORedConditions",
    "PolynomialCalibrator",
];

const XML_NS: &str = "http://www.w3.org/XML/1998/namespace";

/// Computes the MD5 digest of the XTCE document `data`, as 16 bytes: what
/// programs send each other to compare.
///
/// # Arguments
///
/// * `data` - The document's bytes, UTF-8 or UTF-16.
///
/// # Returns
///
/// The digest.
///
/// # Errors
///
/// Fails, as [`encoding`] does, if the document is malformed or isn't
/// one this module reads (see the module documentation).
pub fn digest_bytes(data: &[u8]) -> Result<[u8; 16]> {
    Ok(md5(&encoding(data)?))
}

/// The MD5 digest of the XTCE document `data` (UTF-8 or UTF-16), in lowercase
/// hex.
pub fn digest(data: &[u8]) -> Result<String> {
    Ok(hex(&digest_bytes(data)?))
}

/// The digest of the XTCE document `text`, in lowercase hex.
pub fn digest_string(text: &str) -> Result<String> {
    digest(text.as_bytes())
}

/// Computes the digest of the XTCE document in the file `path`, as 16
/// bytes.
///
/// # Arguments
///
/// * `path` - The file holding the document.
///
/// # Returns
///
/// The digest.
///
/// # Errors
///
/// Fails with an error naming `path` if the file can't be read, and
/// as [`digest_bytes`] does on its contents.
pub fn digest_file_bytes(path: impl AsRef<Path>) -> Result<[u8; 16]> {
    let path = path.as_ref();
    let data = std::fs::read(path)
        .map_err(|e| Error::new(format!("{}: {e}", path.display())))?;
    digest_bytes(&data)
}

/// The digest of the XTCE document in the file `path`, in lowercase hex.
pub fn digest_file(path: impl AsRef<Path>) -> Result<String> {
    Ok(hex(&digest_file_bytes(path)?))
}

/// Computes the MD5 digest of the set of XTCE documents `documents` (each
/// UTF-8 or UTF-16), as 16 bytes.
///
/// # Arguments
///
/// * `documents` - The documents' bytes, in any order.
///
/// # Returns
///
/// The digest of the set.
///
/// # Errors
///
/// Fails, as [`encoding`] does, on the first document it can't read.
pub fn digest_set_bytes<D: AsRef<[u8]>>(documents: &[D]) -> Result<[u8; 16]> {
    let mut codes = documents
        .iter()
        .map(|d| encoding(d.as_ref()))
        .collect::<Result<Vec<_>>>()?;
    codes.sort();
    Ok(md5(&codes.concat()))
}

/// The digest of the set of XTCE documents `documents`, in lowercase hex.
pub fn digest_set<D: AsRef<[u8]>>(documents: &[D]) -> Result<String> {
    Ok(hex(&digest_set_bytes(documents)?))
}

/// Computes the digest of the set of XTCE documents in the files `paths`,
/// as 16 bytes.
///
/// # Arguments
///
/// * `paths` - The files holding the documents, in any order.
///
/// # Returns
///
/// The digest of the set.
///
/// # Errors
///
/// Fails with an error naming the first file that can't be read, and
/// as [`digest_set_bytes`] does on their contents.
pub fn digest_files_bytes<P: AsRef<Path>>(paths: &[P]) -> Result<[u8; 16]> {
    let documents = paths
        .iter()
        .map(|p| {
            let p = p.as_ref();
            std::fs::read(p)
                .map_err(|e| Error::new(format!("{}: {e}", p.display())))
        })
        .collect::<Result<Vec<_>>>()?;
    digest_set_bytes(&documents)
}

/// The digest of the set of XTCE documents in the files `paths`, in
/// lowercase hex.
pub fn digest_files<P: AsRef<Path>>(paths: &[P]) -> Result<String> {
    Ok(hex(&digest_files_bytes(paths)?))
}

/// The digest of the XTCE document `data`, in lowercase hex, after
/// checking that it is valid XTCE: what `xtce-digest` prints.
///
/// # Arguments
///
/// * `data` - The document's bytes, UTF-8 or UTF-16.
///
/// # Returns
///
/// The digest.
///
/// # Errors
///
/// Fails if the document isn't valid XTCE, as
/// [`Document::from_bytes`](crate::Document::from_bytes) reads it.
pub fn checked_digest(data: &[u8]) -> Result<String> {
    // An include is refused as the digest refuses one, saying why, before
    // reading the document would refuse it as --resolve-open does.
    if let Ok(text) = crate::xml::decode(data) {
        let resolve = crate::resolve::Resolutions::default();
        if crate::xinclude::refuse(&text, &resolve).is_err() {
            digest(data)?;
        }
    }
    crate::Document::from_bytes(data)?;
    digest(data)
}

/// 16 bytes as lowercase hex.
pub fn hex(d: &[u8; 16]) -> String {
    d.iter().map(|b| format!("{b:02x}")).collect()
}

/// Computes the canonical encoding of the XTCE document `data`, whose MD5
/// digest is its digest.
///
/// # Arguments
///
/// * `data` - The document's bytes, UTF-8 or UTF-16 as
///            [`decode`](crate::xml::decode) reads them.
///
/// # Returns
///
/// The encoding, the same whichever of UTF-8 and UTF-16 the document is
/// in.
///
/// # Errors
///
/// Fails if the document is in neither UTF-8 nor UTF-16, holds a
/// character XML forbids, is malformed, declares another encoding, has a
/// DOCTYPE or has a root element other than `SpaceSystem`.
pub fn encoding(data: &[u8]) -> Result<Vec<u8>> {
    let text = crate::xml::decode(data)?;
    // XML normalizes every line end to a line feed before anything else.
    let text = crate::xml::Decoded::replaced(
        text.text().replace("\r\n", "\n").replace('\r', "\n"),
    );
    let mut r = Reader::new(&text)?;
    let root = r.root()?;
    let mut scopes = Vec::new();
    let encoded = element(&mut r, &root, true, &mut scopes)?;
    r.finish()?;
    Ok(encoded)
}

fn field(out: &mut Vec<u8>, data: &[u8]) {
    out.extend_from_slice(data.len().to_string().as_bytes());
    out.push(b':');
    out.extend_from_slice(data);
}

/// Namespace declarations of the open elements, innermost last: prefix
/// ("" for the default namespace) to URI ("" when undeclared).
type Scopes = Vec<HashMap<String, String>>;

/// Finds the namespace a prefix is bound to in the open elements.
///
/// # Arguments
///
/// * `scopes` - The open elements' declarations.
/// * `prefix` - The prefix, "" for the default namespace.
///
/// # Returns
///
/// The URI ("" when undeclared), or `None` if `prefix` is not bound.
fn lookup<'s>(scopes: &'s Scopes, prefix: &str) -> Option<&'s str> {
    if prefix == "xml" {
        return Some(XML_NS);
    }
    scopes
        .iter()
        .rev()
        .find_map(|m| m.get(prefix))
        .map(|s| s.as_str())
}

/// A name in Clark notation, `{namespace}local` or `local`.  An
/// unprefixed attribute is in no namespace.
///
/// # Arguments
///
/// * `scopes` - The open elements' namespace declarations.
/// * `qname`  - The name as written, perhaps with a prefix.
/// * `attr`   - Whether it is an attribute's name.
///
/// # Returns
///
/// The expanded name, or `None` if its prefix is unbound.
fn expand(scopes: &Scopes, qname: &str, attr: bool) -> Option<String> {
    let (prefix, local) = match qname.split_once(':') {
        Some((p, l)) => (p, l),
        None => ("", qname),
    };
    if prefix.is_empty() && attr {
        return Some(local.to_string());
    }
    match lookup(scopes, prefix) {
        Some(uri) if !uri.is_empty() => Some(format!("{{{uri}}}{local}")),
        _ if prefix.is_empty() => Some(local.to_string()),
        _ => None,
    }
}

/// Reads an element, whose start tag has just been read, as its encoding.
///
/// # Arguments
///
/// * `r`      - The reader, just past the start tag; the element's end
///              is read too.
/// * `tag`    - The element's start tag.
/// * `root`   - Whether it is the root element, which must be
///              `SpaceSystem`.
/// * `scopes` - The namespace declarations of the elements around it.
///
/// # Returns
///
/// The encoding.
///
/// # Errors
///
/// Fails if the element or its content is malformed, uses an unbound
/// prefix or repeats an attribute, or if `root` is set and the element
/// is not `SpaceSystem`.
fn element<'a>(
    r: &mut Reader<'a>,
    tag: &Tag<'a>,
    root: bool,
    scopes: &mut Scopes,
) -> Result<Vec<u8>> {
    let at = tag.offset();
    let mut raw: Vec<(&str, String)> = Vec::new();
    let mut decls = HashMap::new();
    for a in tag.attrs() {
        let (name, value) = a.map_err(|e| r.error_at(at, e.message))?;
        let value = unescape(value, true)
            .map_err(|m| r.error_at(at, m))?
            .into_owned();
        if name == "xmlns" {
            decls.insert(String::new(), value);
        } else if let Some(p) = name.strip_prefix("xmlns:") {
            decls.insert(p.to_string(), value);
        } else {
            raw.push((name, value));
        }
    }
    scopes.push(decls);
    let unbound = |r: &Reader<'a>, name: &str| {
        r.error_at(at, format!("unbound prefix in {name:?}"))
    };
    let name =
        expand(scopes, tag.name, false).ok_or_else(|| unbound(r, tag.name))?;
    let local = name.rsplit('}').next().unwrap_or("");
    if name.starts_with(&format!("{{{}}}", crate::xinclude::NAMESPACE)) {
        return Err(r.error_at(
            at,
            format!(
                "<{}> is XInclude's, and the digest is of a document as \
                 written, which doesn't follow includes, so it wouldn't \
                 cover what this one includes: read the mission with \
                 its includes in place, as tcsxtce-parse's \
                 Document::read_at and Mission::from_documents do, and \
                 take the mission's digest, or put the SpaceSystem in \
                 its place",
                tag.name
            ),
        ));
    }
    if root && local != "SpaceSystem" {
        return Err(r.error_at(at, "the root element is not SpaceSystem"));
    }
    let mut attrs = Vec::new();
    for (n, value) in raw {
        let n = expand(scopes, n, true).ok_or_else(|| unbound(r, n))?;
        attrs.push((n.into_bytes(), value));
    }
    attrs.sort();
    if attrs.windows(2).any(|w| w[0].0 == w[1].0) {
        return Err(r.error_at(at, "duplicate attribute"));
    }
    let mut items: Vec<Vec<u8>> = Vec::new();
    let mut text = String::new();
    loop {
        match r.next_event()? {
            Event::Start(child) => {
                flush(&mut text, &mut items);
                items.push(element(r, &child, false, scopes)?);
            }
            Event::Text(t) => text.push_str(&t),
            Event::End => break,
        }
    }
    flush(&mut text, &mut items);
    scopes.pop();
    if UNORDERED.contains(&local) {
        items.sort();
    }
    let mut a = Vec::new();
    for (k, v) in &attrs {
        field(&mut a, k);
        field(&mut a, v.as_bytes());
    }
    let mut out = vec![b'E'];
    field(&mut out, name.as_bytes());
    field(&mut out, &a);
    field(&mut out, &items.concat());
    Ok(out)
}

fn is_space_char(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\r')
}

/// Ends a run of text: its encoding, if anything is left once whitespace
/// is trimmed from both ends.
///
/// # Arguments
///
/// * `text`  - The run of text, which is cleared.
/// * `items` - Receives the run's encoding.
fn flush(text: &mut String, items: &mut Vec<Vec<u8>>) {
    let t = text.trim_matches(is_space_char);
    if !t.is_empty() {
        let mut out = vec![b'T'];
        field(&mut out, t.as_bytes());
        items.push(out);
    }
    text.clear();
}

// --- MD5 (RFC 1321) ----------------------------------------------------------

/// Computes the MD5 digest of `data`.
///
/// # Arguments
///
/// * `data` - The bytes to digest.
///
/// # Returns
///
/// The digest, 16 bytes.
pub fn md5(data: &[u8]) -> [u8; 16] {
    const S: [u32; 64] = [
        7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 5, 9, 14,
        20, 5, 9, 14, 20, 5, 9, 14, 20, 5, 9, 14, 20, 4, 11, 16, 23, 4, 11, 16,
        23, 4, 11, 16, 23, 4, 11, 16, 23, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10,
        15, 21, 6, 10, 15, 21,
    ];
    // K[i] = floor(abs(sin(i + 1)) * 2^32), written out so the result
    // doesn't depend on a math library.
    const K: [u32; 64] = [
        0xd76aa478, 0xe8c7b756, 0x242070db, 0xc1bdceee, 0xf57c0faf, 0x4787c62a,
        0xa8304613, 0xfd469501, 0x698098d8, 0x8b44f7af, 0xffff5bb1, 0x895cd7be,
        0x6b901122, 0xfd987193, 0xa679438e, 0x49b40821, 0xf61e2562, 0xc040b340,
        0x265e5a51, 0xe9b6c7aa, 0xd62f105d, 0x02441453, 0xd8a1e681, 0xe7d3fbc8,
        0x21e1cde6, 0xc33707d6, 0xf4d50d87, 0x455a14ed, 0xa9e3e905, 0xfcefa3f8,
        0x676f02d9, 0x8d2a4c8a, 0xfffa3942, 0x8771f681, 0x6d9d6122, 0xfde5380c,
        0xa4beea44, 0x4bdecfa9, 0xf6bb4b60, 0xbebfbc70, 0x289b7ec6, 0xeaa127fa,
        0xd4ef3085, 0x04881d05, 0xd9d4d039, 0xe6db99e5, 0x1fa27cf8, 0xc4ac5665,
        0xf4292244, 0x432aff97, 0xab9423a7, 0xfc93a039, 0x655b59c3, 0x8f0ccc92,
        0xffeff47d, 0x85845dd1, 0x6fa87e4f, 0xfe2ce6e0, 0xa3014314, 0x4e0811a1,
        0xf7537e82, 0xbd3af235, 0x2ad7d2bb, 0xeb86d391,
    ];
    let mut msg = data.to_vec();
    let bits = (data.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bits.to_le_bytes());
    let (mut a0, mut b0, mut c0, mut d0) =
        (0x67452301u32, 0xefcdab89u32, 0x98badcfeu32, 0x10325476u32);
    for chunk in msg.chunks(64) {
        let m: Vec<u32> = chunk
            .chunks(4)
            .map(|w| u32::from_le_bytes([w[0], w[1], w[2], w[3]]))
            .collect();
        let (mut a, mut b, mut c, mut d) = (a0, b0, c0, d0);
        for i in 0..64 {
            let (f, g) = match i / 16 {
                0 => ((b & c) | (!b & d), i),
                1 => ((d & b) | (!d & c), (5 * i + 1) % 16),
                2 => (b ^ c ^ d, (3 * i + 5) % 16),
                _ => (c ^ (b | !d), (7 * i) % 16),
            };
            let f = f.wrapping_add(a).wrapping_add(K[i]).wrapping_add(m[g]);
            a = d;
            d = c;
            c = b;
            b = b.wrapping_add(f.rotate_left(S[i]));
        }
        a0 = a0.wrapping_add(a);
        b0 = b0.wrapping_add(b);
        c0 = c0.wrapping_add(c);
        d0 = d0.wrapping_add(d);
    }
    let mut out = [0u8; 16];
    for (i, v) in [a0, b0, c0, d0].iter().enumerate() {
        out[4 * i..4 * i + 4].copy_from_slice(&v.to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn md5_matches_rfc_1321() {
        assert_eq!(hex(&md5(b"")), "d41d8cd98f00b204e9800998ecf8427e");
        assert_eq!(hex(&md5(b"abc")), "900150983cd24fb0d6963f7d28e17f72");
        assert_eq!(
            hex(&md5(b"12345678901234567890123456789012345678901234567890\
                       123456789012345678901234567890")),
            "57edf4a22be3c955ac49da2e2107b67a"
        );
    }

    #[test]
    fn encoding_ignores_what_does_not_change_the_meaning() {
        let a = "<SpaceSystem xmlns='u' name='S' b='2'><x>hi</x></SpaceSystem>";
        let b = "<?xml version='1.0'?>\n<!-- c -->\n<p:SpaceSystem \
                 xmlns:p='u' b='2' name='S'>\n  <p:x> hi <!-- c --></p:x>\n\
                 </p:SpaceSystem>";
        assert_eq!(digest_string(a).unwrap(), digest_string(b).unwrap());
        assert_eq!(
            encoding(a.as_bytes()).unwrap(),
            b"E14:{u}SpaceSystem15:1:b1:24:name1:S16:E4:{u}x0:5:T2:hi"
        );
    }

    #[test]
    fn set_digest_is_of_the_sorted_encodings() {
        let a = "<SpaceSystem name='A'/>";
        let b = "<SpaceSystem name='B'/>";
        let mut both = encoding(b.as_bytes()).unwrap();
        both.extend(encoding(a.as_bytes()).unwrap());
        assert_eq!(digest_set(&[a]).unwrap(), digest_string(a).unwrap());
        assert_eq!(digest_set(&[b, a]).unwrap(), digest_set(&[a, b]).unwrap());
        assert_ne!(digest_set(&[a, b]).unwrap(), hex(&md5(&both)));
        assert!(digest_set(&[a, "<other/>"]).is_err());
    }

    #[test]
    fn rejects_what_it_cannot_read() {
        for bad in [
            "<SpaceSystem",
            "<other/>",
            "<!DOCTYPE SpaceSystem><SpaceSystem/>",
            "<?xml version='1.0' encoding='ISO-8859-1'?><SpaceSystem/>",
            "<SpaceSystem><a></b></SpaceSystem>",
            "<SpaceSystem p:a='1'/>",
            "<SpaceSystem name='&#1;'/>",
            "<SpaceSystem name='\u{1}'/>",
        ] {
            assert!(digest_string(bad).is_err(), "{bad}");
        }
    }
}
