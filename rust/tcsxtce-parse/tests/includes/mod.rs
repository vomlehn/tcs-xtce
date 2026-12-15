//! The files the XInclude tests read, which the library's tests and the
//! command line's share: a top document and the documents it includes,
//! written into a directory of their own.
//!
//! Each test file that uses it says `mod includes;`, and not every one
//! uses all of it.
#![allow(dead_code)]

use std::path::PathBuf;

/// The namespace of XTCE 1.3.
pub const NS: &str = "http://www.omg.org/spec/XTCE/20250214";

/// XInclude 1.0's namespace.
pub const XI: &str = "http://www.w3.org/2001/XInclude";

/// The line of the top document that its first include is on; each
/// other include is on a line of its own after it, at [`COLUMN`].
pub const FIRST: usize = 8;

/// The line of an included document that its first include is on.
pub const PART_FIRST: usize = 3;

/// The column every include starts at.
pub const COLUMN: usize = 3;

/// A top document, `Top`: a type `U8`, a parameter `X`, and a container
/// `C` of `X` and other entries, then its includes, one to a line from
/// line [`FIRST`].
///
/// # Arguments
///
/// * `entries`  - More of `C`'s entries.
/// * `includes` - What follows the TelemetryMetaData, each on a line.
///
/// # Returns
///
/// The document.
pub fn top(entries: &str, includes: &[&str]) -> String {
    let mut s = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    s += &format!(
        "<SpaceSystem name=\"Top\" xmlns=\"{NS}\" xmlns:xi=\"{XI}\">\n"
    );
    s += "  <TelemetryMetaData>\n";
    s += "    <ParameterTypeSet><IntegerParameterType name=\"U8\" \
          signed=\"false\"><IntegerDataEncoding sizeInBits=\"8\"/>\
          </IntegerParameterType></ParameterTypeSet>\n";
    s += "    <ParameterSet><Parameter name=\"X\" parameterTypeRef=\"U8\"/>\
          </ParameterSet>\n";
    s += &format!(
        "    <ContainerSet><SequenceContainer name=\"C\"><EntryList>\
         <ParameterRefEntry parameterRef=\"X\"/>{entries}</EntryList>\
         </SequenceContainer></ContainerSet>\n"
    );
    s += "  </TelemetryMetaData>\n";
    for i in includes {
        s += &format!("  {i}\n");
    }
    s + "</SpaceSystem>\n"
}

/// A document to include: a SpaceSystem holding parameters of `/Top/U8`
/// on line 2, then its includes, one to a line from line
/// [`PART_FIRST`].
///
/// # Arguments
///
/// * `name`     - The SpaceSystem's name.
/// * `params`   - Its parameters' names; none leaves line 2 empty.
/// * `includes` - What follows, each on a line.
///
/// # Returns
///
/// The document.
pub fn part(name: &str, params: &[&str], includes: &[&str]) -> String {
    let mut s = format!(
        "<SpaceSystem name=\"{name}\" xmlns=\"{NS}\" xmlns:xi=\"{XI}\">\n"
    );
    if !params.is_empty() {
        s += "  <TelemetryMetaData><ParameterSet>";
        for p in params {
            s += &format!(
                "<Parameter name=\"{p}\" parameterTypeRef=\"/Top/U8\"/>"
            );
        }
        s += "</ParameterSet></TelemetryMetaData>";
    }
    s += "\n";
    for i in includes {
        s += &format!("  {i}\n");
    }
    s + "</SpaceSystem>\n"
}

/// An include of a file.
///
/// # Arguments
///
/// * `href` - The file, relative to the including one.
///
/// # Returns
///
/// The element.
pub fn inc(href: &str) -> String {
    format!("<xi:include href=\"{href}\"/>")
}

/// A directory of documents, removed when dropped.
pub struct Files {
    /// The directory.
    pub dir: tempfile::TempDir,
}

impl Files {
    /// Writes documents into a new directory.
    ///
    /// # Arguments
    ///
    /// * `files` - Each document's path in it and its text.
    ///
    /// # Returns
    ///
    /// The directory.
    pub fn new(files: &[(&str, &str)]) -> Files {
        let dir = tempfile::tempdir().expect("a directory");
        for (name, text) in files {
            let p = dir.path().join(name);
            std::fs::create_dir_all(p.parent().expect("a directory"))
                .expect("its directory");
            std::fs::write(&p, text).expect("written");
        }
        Files { dir }
    }

    /// Gives a document's path.
    ///
    /// # Arguments
    ///
    /// * `name` - Its path in the directory.
    ///
    /// # Returns
    ///
    /// The path.
    pub fn path(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }

    /// Gives a document's path as messages name it.
    ///
    /// # Arguments
    ///
    /// * `name` - Its path in the directory.
    ///
    /// # Returns
    ///
    /// The path, as text.
    pub fn name(&self, name: &str) -> String {
        self.path(name).display().to_string()
    }
}

/// Says where an include is, as messages give it.
///
/// # Arguments
///
/// * `file` - The including file's name, as messages give it.
/// * `line` - Its line.
///
/// # Returns
///
/// `file: LINE:COLUMN`.
pub fn at(file: &str, line: usize) -> String {
    format!("{file}: {line}:{COLUMN}")
}

/// An include `--resolve-open xinclude:xml` refuses.
pub struct Refusal {
    /// What it shows.
    pub name: &'static str,
    /// What follows the top document's TelemetryMetaData.
    pub includes: String,
    /// The files beside the top document, each its name and text.
    pub files: Vec<(&'static str, String)>,
    /// A part of the message.
    pub says: &'static str,
}

/// Makes a refusal.
///
/// # Arguments
///
/// * `name`     - What it shows.
/// * `includes` - What follows the top document's TelemetryMetaData.
/// * `says`     - A part of the message.
///
/// # Returns
///
/// The refusal, beside a b.xtce that may be included.
fn refusal(name: &'static str, includes: &str, says: &'static str) -> Refusal {
    Refusal {
        name,
        includes: includes.to_string(),
        files: vec![("b.xtce", part("B", &["Y"], &[]))],
        says,
    }
}

/// The includes `--resolve-open xinclude:xml` refuses, every way.
///
/// # Returns
///
/// The refusals.
pub fn refusals() -> Vec<Refusal> {
    let x = |a: &str| format!("<xi:include href=\"b.xtce\" {a}/>");
    let mut root = refusal(
        "root not a SpaceSystem",
        &inc("b.xtce"),
        "its root element is <TelemetryMetaData>",
    );
    root.files =
        vec![("b.xtce", format!("<TelemetryMetaData xmlns=\"{NS}\"/>"))];
    vec![
        refusal("parse text", &x("parse=\"text\""), "parse=\"text\" is not"),
        refusal("parse other", &x("parse=\"html\""), "neither of the"),
        refusal("parse case", &x("parse=\"XML\""), "neither of the"),
        refusal("xpointer", &x("xpointer=\"x\""), "xpointer is not"),
        refusal("encoding", &x("encoding=\"UTF-8\""), "encoding is not"),
        refusal("accept", &x("accept=\"text/xml\""), "accept is not"),
        refusal(
            "accept-language",
            &x("accept-language=\"en\""),
            "accept-language is not",
        ),
        refusal("unknown attribute", &x("other=\"1\""), "not other"),
        refusal(
            "fallback",
            "<xi:include href=\"b.xtce\"><xi:fallback/></xi:include>",
            "<xi:fallback>, which tcs-xtce doesn't support",
        ),
        refusal(
            "other child",
            "<xi:include href=\"b.xtce\"><Header/></xi:include>",
            "reads nothing in an <xi:include>",
        ),
        refusal(
            "text",
            "<xi:include href=\"b.xtce\">b</xi:include>",
            "holds text",
        ),
        refusal("no href", "<xi:include/>", "it has no href"),
        refusal("empty href", &inc(""), "an empty href"),
        refusal("fragment", &inc("b.xtce#x"), "fragment identifier"),
        refusal("query", &inc("b.xtce?x"), "a query"),
        refusal("http", &inc("http://example.com/b.xtce"), "http: URL"),
        refusal("host", &inc("//example.com/b.xtce"), "names a host"),
        refusal(
            "file host",
            &inc("file://example.com/b.xtce"),
            "names another host",
        ),
        refusal("bad escape", &inc("b%2.xtce"), "not followed by two"),
        refusal("missing file", &inc("none.xtce"), "can't read"),
        refusal(
            "xml:base",
            "<xi:include xml:base=\"d/\" href=\"b.xtce\"/>",
            "an xml:base is in force here",
        ),
        refusal(
            "outside a SpaceSystem",
            "<CommandMetaData><MetaCommandSet>\
             <xi:include href=\"b.xtce\"/></MetaCommandSet>\
             </CommandMetaData>",
            "it is in <MetaCommandSet>",
        ),
        refusal(
            "before CommandMetaData",
            &format!("{}<CommandMetaData/>", inc("b.xtce")),
            "<CommandMetaData> follows an <xi:include>",
        ),
        root,
        refusal(
            "fallback outside",
            "<xi:fallback/>",
            "outside an <xi:include>",
        ),
        refusal(
            "other XInclude element",
            "<xi:other/>",
            "defines only include and fallback",
        ),
    ]
}
