//! Tests of the binding generator's schema reader, [`xsd::parse`], which
//! reads the XTCE schema the bindings are generated from.
//!
//! Ported from the Python `python/tests/compiler/test_xsd.py`.

use std::collections::HashSet;
use std::path::Path;

use regex::Regex;
use tcs_xtce_binding::model::{Group, Particle, Schema};
use tcs_xtce_binding::xsd;

/// The schema the bindings are generated from, as `make references`
/// fetches it, relative to this crate.
const SCHEMA: &str = "../../references/SpaceSystem.xsd";

/// Gathers the descriptions of the elements a content group holds, at any
/// depth.
///
/// # Arguments
///
/// * `group` - The group.
/// * `found` - Where to put the descriptions.
fn group_docs<'a>(group: &'a Group, found: &mut Vec<&'a str>) {
    for item in &group.items {
        match item {
            Particle::Element(e) => found.push(&e.doc),
            Particle::Sequence(g) | Particle::Choice(g) => group_docs(g, found),
        }
    }
}

/// Gathers every description in a schema model.
///
/// # Arguments
///
/// * `schema` - The model.
///
/// # Returns
///
/// Each `doc` the model holds.
fn docs(schema: &Schema) -> Vec<&str> {
    let mut found: Vec<&str> = Vec::new();
    for e in schema.enums.values() {
        found.push(&e.doc);
    }
    for c in schema.complex.values() {
        found.push(&c.doc);
        found.extend(c.attributes.iter().map(|a| a.doc.as_str()));
        if let Some(g) = &c.content {
            group_docs(g, &mut found);
        }
    }
    found
}

/// Splits text into sentences after each full stop that whitespace
/// follows, as Python's `re.split(r"(?<=\.)\s+", text)` does.
///
/// # Arguments
///
/// * `text` - The text.
///
/// # Returns
///
/// The sentences, the whitespace between them left out.
fn sentences(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut prev = None;
    let mut iter = text.char_indices().peekable();
    while let Some((i, c)) = iter.next() {
        if c.is_whitespace() && prev == Some('.') {
            out.push(&text[start..i]);
            while let Some(&(_, w)) = iter.peek() {
                if !w.is_whitespace() {
                    break;
                }
                iter.next();
            }
            start = iter.peek().map_or(text.len(), |&(j, _)| j);
            prev = None;
            continue;
        }
        prev = Some(c);
    }
    out.push(&text[start..]);
    out
}

/// The schema's documentation is OMG's, which OMG does not allow to be
/// redistributed, and the generated code is: so no sentence of it may
/// reach a description the generator writes.
#[test]
fn copies_none_of_omgs_documentation() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(SCHEMA);
    let Ok(text) = std::fs::read_to_string(&path) else {
        eprintln!("skipped: references/SpaceSystem.xsd is fetched by make");
        return;
    };
    let re = Regex::new(r"(?s)<(?:\w+:)?documentation[^>]*>(.*?)</")
        .expect("the pattern compiles");
    let mut omg: HashSet<String> = HashSet::new();
    for cap in re.captures_iter(&text) {
        for s in sentences(&cap[1]) {
            let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
            if s.chars().count() > 30 {
                omg.insert(s);
            }
        }
    }
    assert!(omg.len() > 100, "only {} sentences found", omg.len());
    let schema = xsd::parse(&text).expect("the schema reads");
    let written = docs(&schema);
    assert!(written.len() > 100, "only {} descriptions", written.len());
    let copied: Vec<&str> = written
        .into_iter()
        .filter(|d| omg.iter().any(|s| d.contains(s.as_str())))
        .collect();
    assert!(copied.is_empty(), "copied: {copied:?}");
}
