//! Tests of XInclude in the library: `--resolve-open xinclude`'s readings
//! as [`Document::read_at`] reads a file, what the parser and the
//! run-time codec make of what is included, and the messages that name
//! an included file and its line.

mod includes;
mod xtce;

use includes::{
    at, inc, part, refusals, top, Files, COLUMN, FIRST, PART_FIRST,
};
use tcsxtce_parse::compile::{Compiler, SourceDocument};
use tcsxtce_parse::dynxtce::numbered;
use tcsxtce_parse::dynxtce::{self, Options};
use tcsxtce_parse::model::{Error, Mission, Position};
use tcsxtce_parse::resolve::Resolutions;
use tcsxtce_parse::setting::Spelling;
use tcsxtce_parse::Document;

/// Gives resolutions.
///
/// # Arguments
///
/// * `items` - A `--resolve-open` value.
///
/// # Returns
///
/// The resolutions.
fn resolve(items: &str) -> Resolutions {
    Resolutions::parse(xtce::given([items])).expect("valid resolutions")
}

/// Reads a file as [`Document::read_at`] does.
///
/// # Arguments
///
/// * `f`     - The files.
/// * `name`  - The file to read.
/// * `items` - A `--resolve-open` value.
///
/// # Returns
///
/// The document.
///
/// # Errors
///
/// The message of why it can't be read.
fn read(f: &Files, name: &str, items: &str) -> Result<Document, String> {
    let p = f.path(name);
    let bytes = std::fs::read(&p).expect("the file");
    Document::read_at(&bytes, Some(&p), &resolve(items))
        .map_err(|e| e.render(Spelling::CommandLine))
}

/// Reads a file under `xinclude:xml`, which must fail.
///
/// # Arguments
///
/// * `f`    - The files.
/// * `name` - The file to read.
///
/// # Returns
///
/// Why it can't be read.
fn refused(f: &Files, name: &str) -> String {
    match read(f, name, "xinclude:xml") {
        Ok(_) => panic!("{name} was read"),
        Err(e) => e,
    }
}

/// Compiles a document read from a file, as the command line does.
///
/// # Arguments
///
/// * `f`    - The files.
/// * `name` - The file to read.
///
/// # Returns
///
/// The mission.
///
/// # Errors
///
/// The message of why it can't be read or compiled.
fn compiled(f: &Files, name: &str) -> Result<Mission, String> {
    let doc = read(f, name, "xinclude:xml")?;
    compile(f, name, &doc).map_err(|e| e.render(Spelling::CommandLine))
}

/// Compiles a document read with its includes put in place, named by its
/// file.
///
/// # Arguments
///
/// * `f`    - The files.
/// * `name` - The top file's name, within them.
/// * `doc`  - The document, as read.
///
/// # Returns
///
/// The mission.
///
/// # Errors
///
/// Why it can't be compiled.
fn compile(f: &Files, name: &str, doc: &Document) -> Result<Mission, Error> {
    let sources = vec![SourceDocument::of(f.name(name).into(), doc)];
    let mut c = Compiler::with_sources(vec![&doc.root], false, sources)?;
    // The parts name the top's types by absolute paths starting with its
    // root's name (undefined 101).
    c.resolve = resolve("xinclude:xml,absolute-path:root-named");
    c.compile()
}

/// The names of a document's SpaceSystems, depth first.
///
/// # Arguments
///
/// * `s`   - The SpaceSystem.
/// * `out` - Where the names go, as paths from the root.
/// * `at`  - The path of the SpaceSystem `s` is in.
fn systems(
    s: &tcsxtce_parse::SpaceSystemType,
    out: &mut Vec<String>,
    at: &str,
) {
    let path = format!("{at}/{}", s.name);
    out.push(path.clone());
    for c in &s.space_system {
        systems(c, out, &path);
    }
}

/// Gives the SpaceSystems of a document read under `xinclude:xml`.
///
/// # Arguments
///
/// * `f`    - The files.
/// * `name` - The file to read.
///
/// # Returns
///
/// Their paths.
fn tree(f: &Files, name: &str) -> Vec<String> {
    let doc = read(f, name, "xinclude:xml").unwrap_or_else(|e| panic!("{e}"));
    let mut out = Vec::new();
    systems(&doc.root, &mut out, "");
    out
}

#[test]
fn reject_is_the_default() {
    let f = Files::new(&[
        ("top.xtce", &top("", &[&inc("b.xtce")])),
        ("b.xtce", &part("B", &["Y"], &[])),
    ]);
    for items in ["", "xinclude:reject"] {
        let e = read(&f, "top.xtce", items).unwrap_err();
        assert!(e.starts_with(&format!("{FIRST}:{COLUMN}: ")), "{e}");
        assert!(e.contains("<xi:include href=\"b.xtce\">"), "{e}");
        assert!(e.contains("--resolve-open xinclude:xml"), "{e}");
        assert!(e.contains("xinclude:reject rejects it"), "{e}");
        assert!(e.contains("(incomplete 5)"), "{e}");
    }
    let bytes = std::fs::read(f.path("top.xtce")).unwrap();
    let e = Document::from_bytes(&bytes)
        .unwrap_err()
        .render(Spelling::CommandLine);
    assert!(e.contains("xinclude:reject rejects it"), "{e}");
}

#[test]
fn tcsxtce_0_refuses_it_as_it_did() {
    let f = Files::new(&[
        ("top.xtce", &top("", &[&inc("b.xtce")])),
        ("b.xtce", &part("B", &["Y"], &[])),
    ]);
    for items in ["xinclude:tcsxtce-0", "all:tcsxtce-0"] {
        let e = read(&f, "top.xtce", items).unwrap_err();
        assert!(e.contains("tcs-xtce 0 didn't read"), "{e}");
        assert!(e.contains("doesn't allow in <SpaceSystem>"), "{e}");
        assert!(e.contains("--resolve-open xinclude:xml"), "{e}");
    }
}

#[test]
fn an_include_puts_a_spacesystem_in_its_place() {
    let f = Files::new(&[
        (
            "top.xtce",
            &top(
                "<ParameterRefEntry parameterRef=\"B/Y\"/>",
                &[&inc("sub/b.xtce")],
            ),
        ),
        ("sub/b.xtce", &part("B", &["Y"], &[])),
    ]);
    assert_eq!(tree(&f, "top.xtce"), ["/Top", "/Top/B"]);
    let m = compiled(&f, "top.xtce").unwrap_or_else(|e| panic!("{e}"));
    let text = tcsxtce_parse::dump::dump(&m, &m.recs);
    assert!(text.contains("key: \"/Top/B/Y\""), "{text}");
}

#[test]
fn the_run_time_codec_reads_it_and_digests_it_in_place() {
    let inline = top(
        "",
        &[&part("B", &["Y"], &[])
            .replace("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n", "")],
    );
    let f = Files::new(&[
        ("top.xtce", &top("", &[&inc("b.xtce")])),
        ("b.xtce", &part("B", &["Y"], &[])),
        ("inline.xtce", &inline),
    ]);
    let doc = read(&f, "top.xtce", "xinclude:xml").unwrap();
    // B's parameter Y, which no packet holds, names its type by an
    // absolute path, read as tcs-xtce 0 read it, as unused parameters are
    // checked too.
    let opts = Options {
        resolve: resolve("xinclude:xml,absolute-path:root-named"),
        ..Options::default()
    };
    let m = dynxtce::Mission::from_documents_opts(
        &[("top.xtce".into(), doc)],
        &opts,
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let want = tcsxtce_parse::digest::digest_bytes(
        &std::fs::read(f.path("inline.xtce")).unwrap(),
    )
    .unwrap();
    assert_eq!(m.digest(), want);
}

#[test]
fn includes_nest() {
    let f = Files::new(&[
        ("top.xtce", &top("", &[&inc("sub/b.xtce")])),
        ("sub/b.xtce", &part("B", &["Y"], &[&inc("deeper/d.xtce")])),
        ("sub/deeper/d.xtce", &part("D", &["Z"], &[])),
    ]);
    assert_eq!(tree(&f, "top.xtce"), ["/Top", "/Top/B", "/Top/B/D"]);
    compiled(&f, "top.xtce").unwrap_or_else(|e| panic!("{e}"));
}

#[test]
fn a_diamond_is_not_a_loop() {
    let f = Files::new(&[
        ("top.xtce", &top("", &[&inc("b.xtce"), &inc("c.xtce")])),
        ("b.xtce", &part("B", &[], &[&inc("d.xtce")])),
        ("c.xtce", &part("C", &[], &[&inc("d.xtce")])),
        ("d.xtce", &part("D", &["Z"], &[])),
    ]);
    assert_eq!(
        tree(&f, "top.xtce"),
        ["/Top", "/Top/B", "/Top/B/D", "/Top/C", "/Top/C/D"]
    );
    compiled(&f, "top.xtce").unwrap_or_else(|e| panic!("{e}"));
}

#[test]
fn a_loop_of_two_names_each_include() {
    let f = Files::new(&[
        ("top.xtce", &top("", &[&inc("b.xtce")])),
        ("b.xtce", &part("B", &[], &[&inc("top.xtce")])),
    ]);
    let e = refused(&f, "top.xtce");
    let want = format!(
        "XInclude loop: {} includes {}, {} includes {}:",
        at(&f.name("top.xtce"), FIRST),
        f.name("b.xtce"),
        at(&f.name("b.xtce"), PART_FIRST),
        f.name("top.xtce"),
    );
    assert!(e.contains(&want), "{e}\nwants {want}");
}

#[test]
fn a_loop_of_three_names_each_include() {
    let f = Files::new(&[
        ("top.xtce", &top("", &[&inc("b.xtce")])),
        ("b.xtce", &part("B", &[], &[&inc("c.xtce")])),
        ("c.xtce", &part("C", &[], &[&inc("d.xtce")])),
        ("d.xtce", &part("D", &[], &[&inc("b.xtce")])),
    ]);
    let e = refused(&f, "top.xtce");
    let want = format!(
        "XInclude loop: {} includes {}, {} includes {}, {} includes {}:",
        at(&f.name("b.xtce"), PART_FIRST),
        f.name("c.xtce"),
        at(&f.name("c.xtce"), PART_FIRST),
        f.name("d.xtce"),
        at(&f.name("d.xtce"), PART_FIRST),
        f.name("b.xtce"),
    );
    assert!(e.contains(&want), "{e}\nwants {want}");
    assert!(!e.contains("top.xtce"), "{e}");
}

#[test]
fn a_reading_error_names_the_included_file_and_line() {
    let bad = part("D", &["Z"], &[])
        .replace("<Parameter ", "<Parameter bogus=\"1\" ");
    let f = Files::new(&[
        ("top.xtce", &top("", &[&inc("b.xtce")])),
        ("b.xtce", &part("B", &[], &[&inc("d.xtce")])),
        ("d.xtce", &bad),
    ]);
    let e = refused(&f, "top.xtce");
    let want = format!(
        "{FIRST}:{COLUMN}: in {} at 2:36 (included at {}, which is included \
         here): unexpected attribute \"bogus\"",
        f.name("d.xtce"),
        at(&f.name("b.xtce"), PART_FIRST),
    );
    assert!(e.starts_with(&want), "{e}\nwants {want}");
}

#[test]
fn a_reading_error_after_an_include_is_on_its_own_line() {
    let f = Files::new(&[
        (
            "top.xtce",
            &top(
                "",
                &[&inc("b.xtce"), "<SpaceSystem bogus=\"1\" name=\"E\"/>"],
            ),
        ),
        ("b.xtce", &part("B", &["Y"], &[])),
    ]);
    let e = refused(&f, "top.xtce");
    assert!(
        e.starts_with(&format!("{}:{COLUMN}: unexpected attribute", FIRST + 1)),
        "{e}"
    );
}

#[test]
fn a_parser_issue_names_the_included_file_and_line() {
    let bad = part("B", &["Y"], &[]).replace("/Top/U8", "NoSuch");
    let f = Files::new(&[
        ("top.xtce", &top("", &[&inc("b.xtce")])),
        ("b.xtce", &bad),
    ]);
    let e = compiled(&f, "top.xtce").unwrap_err();
    let want = format!(
        "{}: 2:36: unresolved parameter type reference 'NoSuch'",
        f.name("b.xtce")
    );
    assert!(e.contains(&want), "{e}\nwants {want}");
}

#[test]
fn a_parser_issue_gives_the_included_file_and_line_as_fields() {
    let bad = part("B", &["Y"], &[]).replace("/Top/U8", "NoSuch");
    let f = Files::new(&[
        ("top.xtce", &top("", &[&inc("b.xtce")])),
        ("b.xtce", &bad),
    ]);
    let doc = read(&f, "top.xtce", "xinclude:xml").unwrap();
    let e = compile(&f, "top.xtce", &doc).unwrap_err();
    let i = e
        .issues()
        .iter()
        .find(|i| i.message.contains("'NoSuch'"))
        .unwrap_or_else(|| panic!("{e}"));
    let at = i.location.as_ref().expect("a place");
    assert_eq!(at.document, 0);
    assert_eq!(at.name.as_str(), f.name("b.xtce"));
    assert_eq!(
        at.position,
        Some(Position {
            line: 2,
            column: 36
        })
    );
}

#[test]
fn an_included_file_s_namespace_is_its_own() {
    let bad = part("B", &["Y"], &[])
        .replace(&format!(" xmlns=\"{}\"", includes::NS), "");
    let f = Files::new(&[
        ("top.xtce", &top("", &[&inc("b.xtce")])),
        ("b.xtce", &bad),
    ]);
    let e = compiled(&f, "top.xtce").unwrap_err();
    let want = format!(
        "{}: 1:1: <SpaceSystem> is in no namespace",
        f.name("b.xtce")
    );
    assert!(e.contains(&want), "{e}\nwants {want}");
}

#[test]
fn an_included_file_may_not_use_its_includers_prefixes() {
    let bad = part("B", &["Y"], &[])
        .replace("<TelemetryMetaData>", "<xx:TelemetryMetaData>")
        .replace("</TelemetryMetaData>", "</xx:TelemetryMetaData>");
    let t = top("", &[&inc("b.xtce")]).replace(
        "<SpaceSystem name=\"Top\"",
        &format!("<SpaceSystem xmlns:xx=\"{}\" name=\"Top\"", includes::NS),
    );
    let f = Files::new(&[("top.xtce", &t), ("b.xtce", &bad)]);
    let e = refused(&f, "top.xtce");
    assert!(e.contains("which no xmlns:xx attribute"), "{e}");
    assert!(
        e.contains(&format!("in {} at 2:3", f.name("b.xtce"))),
        "{e}"
    );
}

#[test]
fn escapes_and_file_urls_name_local_files() {
    let f = Files::new(&[("my b.xtce", &part("B", &["Y"], &[]))]);
    let url = format!("file://{}", f.name("my%20b.xtce"));
    std::fs::write(f.path("top.xtce"), top("", &[&inc("my%20b.xtce")]))
        .unwrap();
    std::fs::write(f.path("url.xtce"), top("", &[&inc(&url)])).unwrap();
    assert_eq!(tree(&f, "top.xtce"), ["/Top", "/Top/B"]);
    assert_eq!(tree(&f, "url.xtce"), ["/Top", "/Top/B"]);
}

#[test]
fn every_other_part_of_xinclude_is_refused() {
    for r in refusals() {
        let mut files: Vec<(&str, &str)> =
            r.files.iter().map(|(n, t)| (*n, t.as_str())).collect();
        let t = top("", &[&r.includes]);
        files.push(("top.xtce", &t));
        let f = Files::new(&files);
        let e = refused(&f, "top.xtce");
        assert!(e.contains(r.says), "{}: {e}", r.name);
    }
}

#[test]
fn bytes_have_no_directory_to_include_from() {
    let f = Files::new(&[
        ("top.xtce", &top("", &[&inc("b.xtce")])),
        ("b.xtce", &part("B", &["Y"], &[])),
    ]);
    let bytes = std::fs::read(f.path("top.xtce")).unwrap();
    let e = Document::read_at(&bytes, None, &resolve("xinclude:xml"))
        .unwrap_err()
        .render(Spelling::CommandLine);
    assert!(e.contains("given as its bytes"), "{e}");
    let opts = Options {
        resolve: resolve("xinclude:xml"),
        ..Options::default()
    };
    let e = dynxtce::Mission::read_from_opts(numbered([&bytes[..]]), &opts)
        .unwrap_err()
        .render(Spelling::CommandLine);
    assert!(e.contains("given as its bytes"), "{e}");
}

#[test]
fn the_digest_refuses_an_include() {
    let text = top("", &[&inc("b.xtce")]);
    let e = tcsxtce_parse::digest::digest(text.as_bytes()).unwrap_err();
    assert!(
        e.render(Spelling::CommandLine).contains("is XInclude's"),
        "{e}"
    );
    let e = tcsxtce_parse::digest::checked_digest(text.as_bytes()).unwrap_err();
    assert!(
        e.render(Spelling::CommandLine).contains("is XInclude's"),
        "{e}"
    );
    // A namespace declared and not used is no include.
    tcsxtce_parse::digest::checked_digest(top("", &[]).as_bytes()).unwrap();
}

/// Encodes a document in UTF-16, little-endian, after a byte order mark,
/// its XML declaration naming UTF-16.
///
/// # Arguments
///
/// * `text` - The document.
///
/// # Returns
///
/// The bytes.
fn utf16(text: &str) -> Vec<u8> {
    let text = text.replace("encoding=\"UTF-8\"", "encoding=\"UTF-16\"");
    let mut out = vec![0xFF, 0xFE];
    for u in text.encode_utf16() {
        out.extend_from_slice(&u.to_le_bytes());
    }
    out
}

#[test]
fn files_in_utf16_include_and_are_included() {
    let f = Files::new(&[]);
    let t = top(
        "<ParameterRefEntry parameterRef=\"B/Y\"/>",
        &[&inc("b.xtce")],
    );
    let b = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n{}",
        part("B", &["Y"], &[])
    );
    std::fs::write(f.path("top.xtce"), utf16(&t)).unwrap();
    std::fs::write(f.path("b.xtce"), utf16(&b)).unwrap();
    assert_eq!(tree(&f, "top.xtce"), ["/Top", "/Top/B"]);
    compiled(&f, "top.xtce").unwrap_or_else(|e| panic!("{e}"));
    let bad = b.replace("<Parameter ", "<Parameter bogus=\"1\" ");
    std::fs::write(f.path("b.xtce"), utf16(&bad)).unwrap();
    let e = refused(&f, "top.xtce");
    let want = format!("in {} at 3:36 (included here)", f.name("b.xtce"));
    assert!(e.contains(&want), "{e}\nwants {want}");
}
