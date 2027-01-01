//! Reading XTCE 1.2 documents: each is converted to XTCE 1.3 by
//! the rules tcs-xtcee, the editor, converts with (`tcs-xtce-schema`),
//! taking the reading of every point where the older version is open from
//! `--resolve-open`, and the result is read as any XTCE 1.3 document is,
//! its messages naming the places in the document as it was written. See
//! "Reading XTCE 1.2" in docs/tcs-xtce.rst. tcs-xtce doesn't read
//! XTCE 1.1: a 1.1 document is left to the reader, which refuses it.
//!
//! The document is checked against its own version's schema with
//! libxml2, and the conversion checks its result against XTCE 1.3's.
//! OMG publishes the schemas and doesn't allow them to be shipped:
//! they are found where the editor keeps them, and downloaded only when
//! `--download-schemas` asks for it.

use std::path::Path;

use tcs_xtce_schema::convert::{convert_checked, Answers};
use tcs_xtce_schema::schema::Version;
use tcs_xtce_schema::tree::{Document as Tree, Id};
use tcsxtce_parse::model::DocumentName;
use tcsxtce_parse::resolve::Resolutions;
use tcsxtce_parse::validate::{self, Refusal};
use tcsxtce_parse::xinclude::Origins;
use tcsxtce_parse::Document;

/// The part of the manual on reading older versions, which every message
/// about one points to.
pub const MANUAL: &str = "\"Reading XTCE 1.2\" in the tcs-xtce manual, \
     https://vomlehn.github.io/tcs-xtce/docs/tcs-xtce.html\
     #reading-xtce-1-2";

/// A document of an earlier XTCE version, read.
#[derive(Debug)]
pub struct Older {
    /// The document, converted to XTCE 1.3 and read.
    pub doc: Document,
    /// The XTCE version it is written in.
    pub version: Version,
    /// The descriptive items it has that XTCE 1.3 has no place for, left
    /// out, each with where it was: names, descriptions and ancillary
    /// data, nothing that changes a value.
    pub dropped: Vec<String>,
}

/// Reads a document if it is of XTCE 1.2.
///
/// # Arguments
///
/// * `bytes`    - The file's contents.
/// * `path`     - The file, for messages.
/// * `resolve`  - The `--resolve-open` and `--match-implementation`
///                settings.
/// * `download` - Whether `--download-schemas` allows downloading a schema
///                that isn't on this machine.
///
/// # Returns
///
/// The document converted to XTCE 1.3 and read, with what was left out,
/// or `None` if it isn't of
/// an earlier version, or `--match-implementation
/// element-namespace:yamcs` reads it by its elements' names alone, as it
/// did before tcs-xtce read earlier versions.
///
/// # Errors
///
/// Says why the document can't be read, each place named by its line in
/// the document as it was written.
pub fn read(
    bytes: &[u8],
    path: &Path,
    resolve: &Resolutions,
    download: bool,
) -> Result<Option<Older>, String> {
    if resolve.departs("element-namespace").is_some() {
        return Ok(None);
    }
    let Ok(decoded) = tcsxtce_parse::xml::decode(bytes) else {
        return Ok(None);
    };
    let Ok(tree) = Tree::parse(decoded.text()) else {
        return Ok(None);
    };
    let from = match Version::of_document(&tree) {
        Ok(v) if v < Version::V1_3 => v,
        _ => return Ok(None),
    };
    schemas(&[from, Version::V1_3], download)?;
    let (original, starts) = tree.write_with_starts();
    let lines = tcsxtce_parse::xml::Lines::new(&original);
    let line_of = |id: Option<Id>| -> String {
        id.and_then(|id| starts.iter().find(|(_, i)| *i == id))
            .map(|&(o, _)| {
                let (l, c) = lines.at(o);
                format!("{l}:{c}: ")
            })
            .unwrap_or_default()
    };
    // The document is checked with libxml2, as an XTCE 1.3 document is
    // (the user, 2026-12-19: no Rust validator), which reads xsi:type,
    // as tcs-xtce-schema's own check doesn't; so it is converted without
    // that check.
    let version = match from {
        Version::V1_2 => validate::Version::V1_2,
        Version::V1_3 => unreachable!("only an earlier version is converted"),
    };
    let refused = match validate::check(&decoded, version, resolve, None) {
        Ok(()) => None,
        Err(Refusal::Invalid(invalid)) => Some(invalid.error()),
        Err(Refusal::Unreadable(e) | Refusal::Refused(e)) => Some(e),
    };
    if let Some(e) = refused {
        // The message keeps the marks of the settings it names, which
        // the command line names as options when it writes it.
        let at = if e.line > 0 && e.column > 0 {
            format!("{}:{}: ", e.line, e.column)
        } else if e.line > 0 {
            format!("{}: ", e.line)
        } else {
            String::new()
        };
        return Err(format!(
            "this XTCE {from} document isn't valid against the XTCE {from} \
             schema, so what it means can't be known for certain; correct \
             it first:\n  {at}{}\n(see {MANUAL})",
            e.message
        ));
    }
    let out = convert_checked(&tree, Version::V1_3, &Answers::new(), resolve);
    if !out.refused.is_empty() || !out.needs.is_empty() {
        let mut why: Vec<String> = out
            .refused
            .iter()
            .zip(&out.refused_at)
            .map(|(r, id)| format!("{}{r}", line_of(*id)))
            .collect();
        why.extend(out.needs.iter().map(|n| n.question.clone()));
        // Each is a sentence of its own, as the text after them is.
        for w in &mut why {
            if !w.ends_with('.') {
                w.push('.');
            }
        }
        return Err(format!(
            "this XTCE {from} document can't be read as it is:\n  {}\n\
             Each refusal names the --resolve-open reading that allows it; \
             to convert the document to XTCE 1.3 for good instead, give \
             the values the conversion asks for to tcs-xtcee convert {} \
             --to 1.3 (see {MANUAL})",
            why.join("\n  "),
            path.display()
        ));
    }
    let converted = out.doc.expect("a conversion with no refusal has one");
    let (text, new_starts) = converted.write_with_starts();
    let parts = parts(&new_starts, &starts);
    let origins = Origins::mapped(DocumentName::file(path), &original, &parts);
    let mut doc = Document::read_mapped(text.as_bytes(), origins, resolve)
        .map_err(|e| e.to_string())?;
    // A point XTCE 1.2 settles and XTCE 1.3 leaves open, such as what a
    // CRC's reflectData does, is read as XTCE 1.2 says.
    doc.set_converted_from(&from.to_string());
    Ok(Some(Older {
        doc,
        version: from,
        dropped: out.lost,
    }))
}

/// Makes sure the schemas a conversion needs are on this machine.
///
/// # Arguments
///
/// * `versions` - The versions whose schemas are needed.
/// * `download` - Whether to download one that isn't.
///
/// # Errors
///
/// Names each schema that isn't on this machine, where to download it
/// and where to put it, or says why one couldn't be downloaded or read.
fn schemas(versions: &[Version], download: bool) -> Result<(), String> {
    for &v in versions {
        match v.missing()? {
            None => {
                v.load()?;
            }
            Some(m) if download => {
                v.download(&m)?;
            }
            Some(m) => {
                return Err(format!(
                    "reading an XTCE document of an earlier version needs \
                     OMG's XTCE {v} schema, which OMG doesn't allow tcs-xtce \
                     to ship. {}; or give --download-schemas to have \
                     tcs-xtce download it (see {MANUAL})",
                    capitalized(&m.refused())
                ));
            }
        }
    }
    Ok(())
}

/// Gives a sentence its capital letter.
///
/// # Arguments
///
/// * `s` - The sentence.
///
/// # Returns
///
/// The sentence, its first letter a capital.
fn capitalized(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}

/// Pairs each run of a converted text with where it came from in the
/// text converted.
///
/// # Arguments
///
/// * `new` - Where each element starts in the converted text, by id.
/// * `old` - Where each element starts in the original text, by id.
///
/// # Returns
///
/// The runs, as [`Origins::mapped`] takes them: each element's start in
/// the converted text with its start in the original. An element the
/// conversion made, which has no start in the original, is placed at the
/// start of the element before it.
fn parts(new: &[(usize, Id)], old: &[(usize, Id)]) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> = vec![(0, 0)];
    for &(at, id) in new {
        let from = old
            .iter()
            .find(|(_, i)| *i == id)
            .map(|&(o, _)| o)
            .unwrap_or(out.last().map_or(0, |p| p.1));
        if at == 0 {
            out[0] = (0, from);
        } else {
            out.push((at, from));
        }
    }
    out
}
