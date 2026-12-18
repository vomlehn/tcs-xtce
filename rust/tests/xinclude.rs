//! Tests of XInclude on the command line: `--resolve-open xinclude`'s
//! readings, what is generated from a document that includes others, and
//! the messages that name an included file and its line.

#[path = "../tcsxtce-parse/tests/includes/mod.rs"]
mod includes;

use includes::{at, inc, part, refusals, top, Files, FIRST, PART_FIRST};
use tcs_xtce::cli::run;

/// The readings the tests read their files under: XInclude read, and
/// absolute paths, such as the parts' /Top/U8, starting with a root's
/// name (undefined 101).
const XML: &str = "xinclude:xml,absolute-path:root-named";

/// Runs the command line on a file, dumping its containers.
///
/// # Arguments
///
/// * `f`     - The files.
/// * `name`  - The file to read.
/// * `items` - A `--resolve-open` value, or "" for none.
///
/// # Returns
///
/// The exit status, standard output and standard error.
fn tcs_xtce(f: &Files, name: &str, items: &str) -> (i32, String, String) {
    let mut argv = vec!["--dump-containers".to_string(), f.name(name)];
    if !items.is_empty() {
        argv.insert(0, format!("--resolve-open={items}"));
    }
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let status = run(&argv, &mut out, &mut err);
    (
        status,
        String::from_utf8(out).unwrap(),
        String::from_utf8(err).unwrap(),
    )
}

/// Runs the command line on a file under `xinclude:xml`, which must fail.
///
/// # Arguments
///
/// * `f`    - The files.
/// * `name` - The file to read.
///
/// # Returns
///
/// What it says on standard error.
fn refused(f: &Files, name: &str) -> String {
    let (status, _, err) = tcs_xtce(f, name, XML);
    assert_eq!(status, 1, "{err}");
    err
}

/// Runs the command line on a file under `xinclude:xml`, which must
/// succeed.
///
/// # Arguments
///
/// * `f`    - The files.
/// * `name` - The file to read.
///
/// # Returns
///
/// What it writes.
fn read(f: &Files, name: &str) -> String {
    let (status, out, err) = tcs_xtce(f, name, XML);
    assert_eq!(status, 0, "{err}");
    out
}

/// Generates Python from a file under `xinclude:xml`.
///
/// # Arguments
///
/// * `f`    - The files.
/// * `name` - The file to read.
///
/// # Returns
///
/// The exit status, the code written, or "" if none, and what it says
/// on standard error.
fn python(f: &Files, name: &str) -> (i32, String, String) {
    let d = tempfile::tempdir().unwrap();
    let py = d.path().join("out.py").display().to_string();
    let argv: Vec<String> = [
        &format!("--resolve-open={XML}"),
        "--lang",
        "python",
        &f.name(name),
        &py,
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let status = run(&argv, &mut out, &mut err);
    let code = std::fs::read_to_string(&py).unwrap_or_default();
    (status, code, String::from_utf8(err).unwrap())
}

#[test]
fn reject_is_the_default() {
    let f = Files::new(&[
        ("top.xtce", &top("", &[&inc("b.xtce")])),
        ("b.xtce", &part("B", &["Y"], &[])),
    ]);
    for items in ["", "xinclude:reject"] {
        let (status, _, err) = tcs_xtce(&f, "top.xtce", items);
        assert_eq!(status, 1, "{err}");
        let want = format!(
            "tcs-xtce: {}: {FIRST}: <xi:include href=\"b.xtce\">: an \
             XInclude, which tcs-xtce reads only under --resolve-open \
             xinclude:xml",
            f.name("top.xtce")
        );
        assert!(err.starts_with(&want), "{err}\nwants {want}");
        assert!(err.contains("xinclude:reject rejects it"), "{err}");
    }
    let (status, _, err) = tcs_xtce(&f, "top.xtce", "xinclude:tcsxtce-0");
    assert_eq!(status, 1, "{err}");
    assert!(err.contains("tcs-xtce 0 didn't read"), "{err}");
}

#[test]
fn an_include_is_read_and_generated_from() {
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
    let out = read(&f, "top.xtce");
    assert!(out.contains("key: \"/Top/B/Y\""), "{out}");
    let (status, code, err) = python(&f, "top.xtce");
    assert_eq!(status, 0, "{err}");
    assert!(code.contains("class C"), "{code}");
}

#[test]
fn includes_nest() {
    let f = Files::new(&[
        (
            "top.xtce",
            &top(
                "<ParameterRefEntry parameterRef=\"B/D/Z\"/>",
                &[&inc("sub/b.xtce")],
            ),
        ),
        ("sub/b.xtce", &part("B", &["Y"], &[&inc("deeper/d.xtce")])),
        ("sub/deeper/d.xtce", &part("D", &["Z"], &[])),
    ]);
    let out = read(&f, "top.xtce");
    assert!(out.contains("key: \"/Top/B/D/Z\""), "{out}");
}

#[test]
fn a_diamond_is_not_a_loop() {
    let f = Files::new(&[
        (
            "top.xtce",
            &top(
                "<ParameterRefEntry parameterRef=\"B/D/Z\"/>\
                 <ParameterRefEntry parameterRef=\"C/D/Z\"/>",
                &[&inc("b.xtce"), &inc("c.xtce")],
            ),
        ),
        ("b.xtce", &part("B", &[], &[&inc("d.xtce")])),
        ("c.xtce", &part("C", &[], &[&inc("d.xtce")])),
        ("d.xtce", &part("D", &["Z"], &[])),
    ]);
    let out = read(&f, "top.xtce");
    assert!(out.contains("key: \"/Top/B/D/Z\""), "{out}");
    assert!(out.contains("key: \"/Top/C/D/Z\""), "{out}");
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
        ("c.xtce", &part("C", &[], &[&inc("top.xtce")])),
    ]);
    let e = refused(&f, "top.xtce");
    let want = format!(
        "XInclude loop: {} includes {}, {} includes {}, {} includes {}:",
        at(&f.name("top.xtce"), FIRST),
        f.name("b.xtce"),
        at(&f.name("b.xtce"), PART_FIRST),
        f.name("c.xtce"),
        at(&f.name("c.xtce"), PART_FIRST),
        f.name("top.xtce"),
    );
    assert!(e.contains(&want), "{e}\nwants {want}");
}

#[test]
fn a_reading_error_names_the_included_file_and_line() {
    let bad = part("B", &["Y"], &[])
        .replace("<Parameter ", "<Parameter bogus=\"1\" ");
    let f = Files::new(&[
        ("top.xtce", &top("", &[&inc("b.xtce")])),
        ("b.xtce", &bad),
    ]);
    let e = refused(&f, "top.xtce");
    let want = format!(
        "tcs-xtce: {}: {FIRST}: in {} at 2:36 (included here): unexpected \
         attribute \"bogus\"",
        f.name("top.xtce"),
        f.name("b.xtce"),
    );
    assert!(e.starts_with(&want), "{e}\nwants {want}");
}

#[test]
fn a_parser_issue_names_the_included_file_and_line() {
    let bad = part("B", &["Y"], &[]).replace("/Top/U8", "NoSuch");
    let f = Files::new(&[
        ("top.xtce", &top("", &[&inc("b.xtce")])),
        ("b.xtce", &bad),
    ]);
    let (status, _, e) = python(&f, "top.xtce");
    assert_eq!(status, 1, "{e}");
    let want = format!(
        "{}: 2:36: unresolved parameter type reference 'NoSuch'",
        f.name("b.xtce")
    );
    assert!(e.contains(&want), "{e}\nwants {want}");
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
