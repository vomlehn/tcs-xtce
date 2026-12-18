//! What the tcs-xtce crate's integration tests share: where the repository
//! is, running the C compiler and Python on generated code, and running
//! the command line on a document of any XTCE version.
//!
//! Each test file that uses it says `mod support;`, and not every one uses
//! all of it.
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::Command;

/// Gives the top of the repository.
///
/// # Returns
///
/// The directory above the `rust` crate.
pub fn top() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the crate is in the repository")
        .to_path_buf()
}

/// Gives the demo mission's path.
///
/// # Returns
///
/// `tests/mission/demo.xtce`, at the top of the repository.
pub fn demo() -> String {
    top()
        .join("tests/mission/demo.xtce")
        .to_string_lossy()
        .into_owned()
}

/// Gives the `--resolve-open` readings the demo mission is read with, from
/// `tests/mission/demo-resolve-open.txt`, which the Makefile reads too.
///
/// # Returns
///
/// The readings, separated by commas.
///
/// # Panics
///
/// If the file can't be read.
pub fn demo_readings() -> String {
    let path = top().join("tests/mission/demo-resolve-open.txt");
    let text = std::fs::read_to_string(path).expect("the demo's readings");
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .collect::<Vec<_>>()
        .join(",")
}

/// Says whether a C compiler is at hand, for the tests that compile a
/// generated header.
///
/// # Returns
///
/// Whether `cc` runs.
pub fn have_cc() -> bool {
    Command::new("cc")
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success())
}

/// Checks that a generated header compiles without warnings.
///
/// # Arguments
///
/// * `code`  - The header.
/// * `langs` - The languages to compile it as: `c`, `c++` or both.
///
/// # Panics
///
/// If the compiler fails or warns, with what it said.
pub fn assert_compiles(code: &str, langs: &[&str]) {
    let d = tempfile::tempdir().unwrap();
    let header = d.path().join("sat.h");
    std::fs::write(&header, code).unwrap();
    let include = format!("-I{}", top().join("cpp/include").display());
    for lang in langs {
        let (cc, std) = if *lang == "c" {
            ("cc", "-std=c11")
        } else {
            ("c++", "-std=c++20")
        };
        let out = Command::new(cc)
            .args(["-x", lang, std, "-Wall", "-Wextra", "-Werror"])
            .args(["-fsyntax-only", &include])
            .arg(&header)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{lang}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

/// Runs Python on a generated module, with the repository's `tcsxtce`
/// runtime on its path.
///
/// # Arguments
///
/// * `code`   - The module's source, imported as `sat`.
/// * `script` - The Python to run after the module is written.
///
/// # Returns
///
/// What the script printed, or `None` if there is no `python3` to run it.
///
/// # Panics
///
/// If the script fails.
pub fn run_python(code: &str, script: &str) -> Option<String> {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("sat.py"), code).unwrap();
    let path = format!(
        "import sys; sys.path[:0] = [{:?}, {:?}]\n",
        top().join("python").to_string_lossy(),
        d.path().to_string_lossy()
    );
    let out = match Command::new("python3")
        .args(["-I", "-c", &(path + script)])
        .output()
    {
        Ok(o) => o,
        Err(_) => {
            eprintln!("no python3: not run");
            return None;
        }
    };
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{err}");
    Some(String::from_utf8(out.stdout).unwrap())
}

/// Turns hexadecimal text into bytes.
///
/// # Arguments
///
/// * `h` - The text, two digits a byte.
///
/// # Returns
///
/// The bytes.
pub fn unhex(h: &str) -> Vec<u8> {
    (0..h.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&h[i..i + 2], 16).unwrap())
        .collect()
}

/// The namespace of XTCE 1.1.
pub const NS11: &str = "http://www.omg.org/space/xtce";

/// The namespace of XTCE 1.2.
pub const NS12: &str = "http://www.omg.org/spec/XTCE/20180204";

/// The namespace of XTCE 1.3.
pub const NS13: &str = "http://www.omg.org/spec/XTCE/20250214";

/// Makes a document: a SpaceSystem in a namespace, holding some XTCE.
///
/// # Arguments
///
/// * `ns`     - The XTCE namespace.
/// * `inside` - What the SpaceSystem holds.
///
/// # Returns
///
/// The document.
pub fn doc(ns: &str, inside: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <SpaceSystem xmlns=\"{ns}\" name=\"Demo\">\n{inside}\n\
         </SpaceSystem>\n"
    )
}

/// Runs the tcs-xtce command line on a document written to a file.
///
/// # Arguments
///
/// * `text` - The document.
/// * `opts` - Options before the file, a dump option among them.
///
/// # Returns
///
/// The exit status, standard output and standard error.
pub fn cli<S: AsRef<str>>(text: &str, opts: &[S]) -> (i32, String, String) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("mission.xtce");
    std::fs::write(&path, text).unwrap();
    let mut argv: Vec<String> =
        opts.iter().map(|o| o.as_ref().to_string()).collect();
    argv.push(path.to_string_lossy().into_owned());
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let status = tcs_xtce::cli::run(&argv, &mut out, &mut err);
    (
        status,
        String::from_utf8(out).unwrap(),
        String::from_utf8(err).unwrap(),
    )
}

/// Checks that an older document is refused, naming an open point.
///
/// # Arguments
///
/// * `text`    - The older document.
/// * `opts`    - Options before the file.
/// * `tag`     - The point's tag, which the refusal must name.
/// * `offered` - The readings the refusal must offer; none for a point
///               tcs-xtce has no reading of, which it must say.
///
/// # Panics
///
/// If the document is read, or the refusal doesn't say so.
pub fn refused<S: AsRef<str>>(
    text: &str,
    opts: &[S],
    tag: &str,
    offered: &[&str],
) {
    let (status, _, err) = cli(text, opts);
    assert_eq!(status, 1, "{err}");
    assert!(err.contains(&format!("{tag}:reject")), "{err}");
    if offered.is_empty() {
        assert!(err.contains("tcs-xtce has no reading of it"), "{err}");
    }
    for r in offered {
        assert!(err.contains(r), "{err}");
    }
}

/// Checks that an older document reads as its 1.3 equivalent does.
///
/// # Arguments
///
/// * `older` - The older document.
/// * `newer` - The 1.3 equivalent.
/// * `opts`  - Options before the file, for both.
///
/// # Panics
///
/// If the older document isn't read, or reads otherwise.
pub fn same<S: AsRef<str>>(older: &str, newer: &str, opts: &[S]) {
    let a = cli(older, opts);
    let b = cli(newer, opts);
    assert_eq!(a.0, 0, "{}", a.2);
    assert_eq!(a, b);
}
