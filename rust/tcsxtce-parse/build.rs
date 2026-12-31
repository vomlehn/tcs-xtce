//! Writes the lists of the open points of XTCE that `--resolve-open`
//! names from src/issues/, which holds one file or more per point, so
//! that branches that each add or change a point never edit the same
//! line (src/issues/README says what each file holds):
//!
//! * `$OUT_DIR/issues.rs`, the slice `resolve::ISSUES` is, from each
//!   `<tag>.rs`;
//! * `$OUT_DIR/not_implemented.rs`, the resolutions not implemented,
//!   from each `<tag>.not-implemented.rs`;
//! * `$OUT_DIR/not_built.rs`, the resolutions not built yet, from each
//!   `<tag>.not-built.rs`.
//!
//! Each list is in the order of the tags, alphabetical, as the manual's
//! table of `--resolve-open` lists them. A file whose name has none of
//! those forms, other than the README, fails the build, naming it.

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

/// The directory of the points' files, relative to the crate's.
const ISSUES_DIR: &str = "src/issues";

/// The files of that directory that hold no point.
const OTHERS: &[&str] = &["README"];

/// Each tag with the path of its file, in the order of the tags.
type Files = BTreeMap<String, PathBuf>;

/// What a file of the directory holds, which the part of its name after
/// the tag says.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    /// `<tag>.rs`: the point's `issue(...)` or `was(...)`.
    Issue,
    /// `<tag>.not-built.rs`: the resolutions tcs-xtce is to build and
    /// hasn't yet, each with why.
    NotBuilt,
    /// `<tag>.not-implemented.rs`: the resolutions tcs-xtce leaves to a
    /// processor of the data, each with why.
    NotImplemented,
}

/// Each kind of file, with the end of its name after the tag and the
/// file of `$OUT_DIR` its list goes into, in the order the names are
/// tried: the longest ends first, as `.rs` ends them all.
const KINDS: [(Kind, &str, &str); 3] = [
    (
        Kind::NotImplemented,
        ".not-implemented.rs",
        "not_implemented.rs",
    ),
    (Kind::NotBuilt, ".not-built.rs", "not_built.rs"),
    (Kind::Issue, ".rs", "issues.rs"),
];

/// Tells whether a tag has the form of a `--resolve-open` name: lower
/// case letters and digits in words joined by single hyphens.
///
/// # Arguments
///
/// * `tag` - The tag, as a file's name gives it.
///
/// # Returns
///
/// Whether it has that form.
fn is_tag(tag: &str) -> bool {
    !tag.is_empty()
        && tag.split('-').all(|word| {
            !word.is_empty()
                && word
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
}

/// Sorts a file of the directory by its name: what it holds and the
/// point's tag.
///
/// # Arguments
///
/// * `name` - The file's name.
///
/// # Returns
///
/// What it holds and the tag, or `None` for a file of [`OTHERS`].
///
/// # Errors
///
/// A message naming the file and the forms its name may take, where it
/// has none of them.
fn classify(name: &str) -> Result<Option<(Kind, String)>, String> {
    if OTHERS.contains(&name) {
        return Ok(None);
    }
    for (kind, end, _) in KINDS {
        if let Some(tag) = name.strip_suffix(end) {
            if is_tag(tag) {
                return Ok(Some((kind, tag.to_string())));
            }
        }
    }
    Err(format!(
        "{ISSUES_DIR}/{name}: the name isn't <tag>.rs, \
         <tag>.not-implemented.rs or <tag>.not-built.rs, <tag> being \
         an open point's --resolve-open name (lower case letters, digits \
         and single hyphens), as {ISSUES_DIR}/README says: rename the \
         file, or move it out of the directory"
    ))
}

/// Lists the directory's files by kind, each kind's by tag.
///
/// # Arguments
///
/// * `dir` - The directory.
///
/// # Returns
///
/// For each kind, each tag with its file's path.
///
/// # Errors
///
/// A message naming the directory or the file that can't be read, whose
/// name has no form [`classify`] knows, or a file of a kind other than
/// [`Kind::Issue`] whose point has no `<tag>.rs`.
fn list(dir: &Path) -> Result<BTreeMap<Kind, Files>, String> {
    let entries = fs::read_dir(dir)
        .map_err(|e| format!("{}: can't list it: {e}", dir.display()))?;
    let mut out: BTreeMap<Kind, Files> = BTreeMap::new();
    for entry in entries {
        let entry = entry
            .map_err(|e| format!("{}: can't list it: {e}", dir.display()))?;
        let name = entry.file_name();
        let Some(name) = name.to_str() else {
            return Err(format!(
                "{}: a file's name isn't UTF-8: rename it to <tag>.rs or \
                 another form {ISSUES_DIR}/README gives",
                entry.path().display()
            ));
        };
        if let Some((kind, tag)) = classify(name)? {
            out.entry(kind).or_default().insert(tag, entry.path());
        }
    }
    let issues = out.get(&Kind::Issue).cloned().unwrap_or_default();
    for (kind, files) in &out {
        if let Some(tag) = files.keys().find(|t| !issues.contains_key(*t)) {
            let end = KINDS.iter().find(|k| k.0 == *kind).map_or("", |k| k.1);
            return Err(format!(
                "{ISSUES_DIR}/{tag}{end}: there is no {ISSUES_DIR}/{tag}.rs, \
                 the open point it belongs to: add that file, or correct \
                 the tag in this one's name"
            ));
        }
    }
    Ok(out)
}

/// Writes one list as Rust: a slice of the files' expressions, each
/// included where it is, in the order of the tags, or, for a kind other
/// than [`Kind::Issue`], of each tag paired with its file's expression.
///
/// # Arguments
///
/// * `kind`  - What the files hold.
/// * `files` - Each tag with its file's path, in the order of the tags.
///
/// # Returns
///
/// The text of the list.
fn slice(kind: Kind, files: &Files) -> String {
    let mut out = String::from("&[\n");
    for (tag, path) in files {
        let path = path.display().to_string();
        if kind == Kind::Issue {
            out += &format!("    include!({path:?}),\n");
        } else {
            out += &format!("    ({tag:?}, include!({path:?})),\n");
        }
    }
    out + "]\n"
}

/// Writes the three lists into `$OUT_DIR`.
///
/// # Errors
///
/// A message saying what is wrong: an environment variable cargo sets
/// missing, a file of the directory [`list`] refuses, or a list that
/// can't be written.
fn main() -> Result<(), String> {
    let crate_dir = env::var_os("CARGO_MANIFEST_DIR")
        .ok_or("CARGO_MANIFEST_DIR isn't set: build the crate with cargo")?;
    let out_dir = env::var_os("OUT_DIR")
        .ok_or("OUT_DIR isn't set: build the crate with cargo")?;
    let dir = Path::new(&crate_dir).join(ISSUES_DIR);
    // Cargo runs this again when any file in the directory is added,
    // removed or changed.
    println!("cargo:rerun-if-changed={ISSUES_DIR}");
    let lists = list(&dir)?;
    for (kind, _, file) in KINDS {
        let text = slice(kind, &lists.get(&kind).cloned().unwrap_or_default());
        let path = Path::new(&out_dir).join(file);
        fs::write(&path, text)
            .map_err(|e| format!("{}: can't write it: {e}", path.display()))?;
    }
    Ok(())
}
