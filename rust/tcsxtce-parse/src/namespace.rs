//! Finds elements outside XTCE 1.3's namespace, which tcs-xtce refuses
//! unless `--match-implementation element-namespace:yamcs` reads them by
//! their local names alone, as Yamcs does.

use std::collections::HashMap;

use crate::generated::NAMESPACE;
use crate::xml::{unescape, Event, Reader, Tag};

/// The namespaces of the earlier XTCE versions, each with its version.
/// tcs-xtce reads XTCE 1.2 documents by converting them and doesn't read
/// XTCE 1.1 at all: 1.1 is here only so that a refusal names it.
const EARLIER: [(&str, &str); 2] = [
    ("http://www.omg.org/space/xtce", "1.1"),
    ("http://www.omg.org/spec/XTCE/20180204", "1.2"),
];

/// The earlier XTCE version tcs-xtce doesn't read at all.
pub const UNREAD: &str = "1.1";

/// An element outside XTCE 1.3's namespace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Foreign {
    /// Where its start tag is, in bytes from the document's start.
    pub offset: usize,
    /// Its name, as written.
    pub element: String,
    /// Its namespace; empty when it is in none.
    pub namespace: String,
}

impl Foreign {
    /// Says what is wrong and how to put it right, naming the setting
    /// that relaxes it in this crate's terms.
    ///
    /// # Returns
    ///
    /// The text, without where the element is.
    pub fn message(&self) -> String {
        crate::setting::render(
            &self.marked_message(),
            crate::setting::Spelling::Library,
        )
    }

    /// Says what is wrong and how to put it right, as
    /// [`Foreign::message`] does, with the setting that relaxes it marked,
    /// as an [`Issue`](crate::model::Issue)'s message holds it.
    ///
    /// # Returns
    ///
    /// The text, without where the element is.
    pub(crate) fn marked_message(&self) -> String {
        let yamcs = "or give \x01--match-implementation \
                     element-namespace:yamcs to read elements by their \
                     names alone, as Yamcs does";
        let el = &self.element;
        let ns = &self.namespace;
        if let Some((_, v)) = EARLIER.iter().find(|(n, _)| *n == ns) {
            if *v == UNREAD {
                return format!(
                    "<{el}> is in XTCE {v}'s namespace, {ns}, and tcs-xtce \
                     reads XTCE 1.2 and 1.3 only: rewrite the document in \
                     XTCE 1.3, {yamcs}"
                );
            }
            return format!(
                "<{el}> is in XTCE {v}'s namespace, {ns}, and tcs-xtce \
                 reads XTCE 1.3: convert the document to XTCE 1.3 with \
                 tcs-xtcee, {yamcs}"
            );
        }
        let found = if ns.is_empty() {
            "in no namespace".to_string()
        } else {
            format!("in the namespace {ns}")
        };
        format!(
            "<{el}> is {found}, not XTCE 1.3's, {NAMESPACE}: declare it, as \
             xmlns=\"{NAMESPACE}\" on the root SpaceSystem, {yamcs}"
        )
    }
}

/// Says why a root element in an earlier XTCE version's namespace is
/// refused: this library, and its C and Python bridges, read XTCE 1.3
/// alone, and tcs-xtce reads XTCE 1.1 not at all.
///
/// # Arguments
///
/// * `root` - The root element's start tag.
///
/// # Returns
///
/// The refusal, naming, for an XTCE 1.2 document, the tcs-xtce command,
/// which reads it, and tcs-xtcee, which converts it; `None` if the
/// element isn't in an earlier version's namespace.
pub fn earlier(root: &Tag<'_>) -> Option<String> {
    let ns = push_scope(root, &mut Vec::new());
    let (_, v) = EARLIER.iter().find(|(n, _)| *n == ns)?;
    // Short enough for the C bridge's message, 255 bytes.
    if *v == UNREAD {
        return Some(format!(
            "<{}> is in XTCE {v}'s namespace, and tcs-xtce reads XTCE 1.2 \
             and 1.3 only: rewrite the document in XTCE 1.3",
            root.name
        ));
    }
    Some(format!(
        "<{}> is in XTCE {v}'s namespace, and this library reads XTCE 1.3 \
         alone: read the document with the tcs-xtce command, or convert it \
         with tcs-xtcee convert FILE --to 1.3 (see \"Reading XTCE 1.2\" in \
         the tcs-xtce manual)",
        root.name
    ))
}

/// Finds the first element outside XTCE 1.3's namespace.
///
/// # Arguments
///
/// * `text` - The document's text.
///
/// # Returns
///
/// The element, or `None` if every one is in the namespace, or the text
/// isn't XML the reader takes, which reading the document reports.
pub fn first_foreign(text: &[u8]) -> Option<Foreign> {
    first_foreign_in(&crate::xml::decode(text).ok()?)
}

/// Finds the first element outside XTCE 1.3's namespace in a document
/// already decoded, whatever encoding its declaration names.
///
/// # Arguments
///
/// * `text` - The document's decoded text.
///
/// # Returns
///
/// As [`first_foreign`] gives it.
pub fn first_foreign_in(text: &crate::xml::Decoded<'_>) -> Option<Foreign> {
    let mut r = Reader::new(text).ok()?;
    r.allow_earlier();
    let root = r.root().ok()?;
    let mut scopes: Vec<HashMap<String, String>> = Vec::new();
    if let Some(f) = enter(&root, &mut scopes) {
        return Some(f);
    }
    while !scopes.is_empty() {
        match r.next_event().ok()? {
            Event::Start(t) => {
                if let Some(f) = enter(&t, &mut scopes) {
                    return Some(f);
                }
            }
            Event::End => {
                scopes.pop();
            }
            Event::Text(_) => {}
        }
    }
    None
}

/// Opens an element: records its namespace declarations and says
/// whether it is outside XTCE 1.3's namespace.
///
/// # Arguments
///
/// * `tag`    - Its start tag.
/// * `scopes` - The declarations of the open elements, innermost last:
///              prefix ("" for the default namespace) to namespace.
///
/// # Returns
///
/// The element, if it is outside the namespace.
fn enter(
    tag: &Tag<'_>,
    scopes: &mut Vec<HashMap<String, String>>,
) -> Option<Foreign> {
    let namespace = push_scope(tag, scopes);
    (namespace != NAMESPACE).then(|| Foreign {
        offset: tag.offset(),
        element: tag.name.to_string(),
        namespace,
    })
}

/// Opens an element: records its namespace declarations, and finds the
/// namespace its name is in.
///
/// # Arguments
///
/// * `tag`    - Its start tag.
/// * `scopes` - The declarations of the open elements, innermost last:
///              prefix ("" for the default namespace) to namespace; the
///              element's own are pushed, for the caller to pop at its
///              end.
///
/// # Returns
///
/// The namespace; empty for none, or for a prefix nothing binds.
pub(crate) fn push_scope(
    tag: &Tag<'_>,
    scopes: &mut Vec<HashMap<String, String>>,
) -> String {
    let mut decls = HashMap::new();
    for (name, value) in tag.attrs().flatten() {
        let prefix = if name == "xmlns" {
            ""
        } else if let Some(p) = name.strip_prefix("xmlns:") {
            p
        } else {
            continue;
        };
        let value = unescape(value, true)
            .map_or_else(|_| value.to_string(), std::borrow::Cow::into_owned);
        decls.insert(prefix.to_string(), value);
    }
    scopes.push(decls);
    let prefix = tag.name.split_once(':').map_or("", |(p, _)| p);
    lookup(scopes, prefix).unwrap_or_default()
}

/// Finds the namespace a prefix is bound to in the open elements.
///
/// # Arguments
///
/// * `scopes` - The open elements' declarations, innermost last.
/// * `prefix` - The prefix, "" for the default namespace.
///
/// # Returns
///
/// The namespace, or `None` if nothing binds the prefix.
pub(crate) fn lookup(
    scopes: &[HashMap<String, String>],
    prefix: &str,
) -> Option<String> {
    scopes.iter().rev().find_map(|m| m.get(prefix)).cloned()
}
