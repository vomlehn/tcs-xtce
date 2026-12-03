//! The `xtce-digest` command: what it prints for each document and set,
//! and how it fails.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use tcsxtce_parse::digest::{digest, digest_set};

/// The XTCE namespace the documents are in.
const NS: &str = "http://www.omg.org/spec/XTCE/20250214";

/// A small XTCE document: SpaceSystem `name` with parameter types and
/// parameters given in the order `swap` says.
///
/// # Arguments
///
/// * `name` - The root SpaceSystem's name.
/// * `swap` - Whether to list the types and parameters the other way
///            round, which doesn't change what the document means.
///
/// # Returns
///
/// The document.
fn doc(name: &str, swap: bool) -> String {
    let mut types = vec![
        "<IntegerParameterType name=\"U8\"><IntegerDataEncoding \
         sizeInBits=\"8\"/></IntegerParameterType>",
        "<IntegerParameterType name=\"U16\"><IntegerDataEncoding \
         sizeInBits=\"16\"/></IntegerParameterType>",
    ];
    let mut params = vec![
        "<Parameter name=\"A\" parameterTypeRef=\"U8\"/>",
        "<Parameter name=\"B\" parameterTypeRef=\"U16\"/>",
    ];
    if swap {
        types.reverse();
        params.reverse();
    }
    format!(
        "<SpaceSystem xmlns=\"{NS}\" name=\"{name}\"><TelemetryMetaData>\
         <ParameterTypeSet>{}</ParameterTypeSet><ParameterSet>{}\
         </ParameterSet></TelemetryMetaData></SpaceSystem>",
        types.concat(),
        params.concat()
    )
}

/// Writes documents to files in a new directory.
///
/// # Arguments
///
/// * `dir`   - The directory, under the test's target directory.
/// * `texts` - The documents' text.
///
/// # Returns
///
/// The files' paths, in order.
fn files(dir: &str, texts: &[&str]) -> Vec<PathBuf> {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join(dir);
    std::fs::create_dir_all(&d).unwrap();
    texts
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let p = d.join(format!("f{i}.xtce"));
            std::fs::write(&p, t).unwrap();
            p
        })
        .collect()
}

/// Runs `xtce-digest`.
///
/// # Arguments
///
/// * `args` - Its arguments.
///
/// # Returns
///
/// What it did.
fn run(args: &[&std::ffi::OsStr]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtce-digest"))
        .args(args)
        .output()
        .unwrap()
}

/// Its output as text.
///
/// # Arguments
///
/// * `b` - Bytes it wrote.
///
/// # Returns
///
/// The text.
fn text(b: &[u8]) -> String {
    String::from_utf8(b.to_vec()).unwrap()
}

#[test]
fn prints_each_file_and_its_digest_in_order() {
    let (a, b) = (doc("Sat", false), doc("Sat", true));
    let names = files("each", &[&a, &b, &a]);
    let out = run(&names.iter().map(|p| p.as_os_str()).collect::<Vec<_>>());
    assert!(out.status.success());
    let da = digest(a.as_bytes()).unwrap();
    let want: Vec<String> = names
        .iter()
        .map(|n| format!("{}: {da}", n.display()))
        .collect();
    // The two orders mean the same, so they have the same digest.
    assert_eq!(text(&out.stdout).lines().collect::<Vec<_>>(), want);
}

#[test]
fn errors_end_with_failure() {
    let good = doc("Sat", false);
    for (i, bad) in ["<SpaceSystem", "<other/>"].iter().enumerate() {
        let names = files(&format!("bad{i}"), &[&good, bad, &good]);
        let out = run(&names.iter().map(|p| p.as_os_str()).collect::<Vec<_>>());
        assert_eq!(out.status.code(), Some(1));
        // The files before it are reported, and none after it.
        let d = digest(good.as_bytes()).unwrap();
        assert_eq!(text(&out.stdout), format!("{}: {d}\n", names[0].display()));
        let err = text(&out.stderr);
        let start = format!("xtce-digest: {}: ", names[1].display());
        assert!(err.starts_with(&start), "{err}");
    }
    let out = run(&["/nonexistent/x.xtce".as_ref()]);
    assert_eq!(out.status.code(), Some(1));
}

#[test]
fn set() {
    let (a, b) = (doc("Sat", false), doc("Other", false));
    let names = files("set", &[&b, &a, "<other/>"]);
    let out =
        run(&["--set".as_ref(), names[0].as_os_str(), names[1].as_os_str()]);
    assert!(out.status.success());
    let want = digest_set(&[a.as_bytes(), b.as_bytes()]).unwrap();
    assert_eq!(text(&out.stdout), format!("{want}\n"));
    let out =
        run(&["--set".as_ref(), names[1].as_os_str(), names[2].as_os_str()]);
    assert_eq!((out.status.code(), text(&out.stdout)), (Some(1), "".into()));
    let start = format!("xtce-digest: {}: ", names[2].display());
    assert!(text(&out.stderr).starts_with(&start));
}

#[test]
fn needs_a_file() {
    assert_eq!(run(&[]).status.code(), Some(2));
}
