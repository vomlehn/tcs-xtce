//! What the tcs-xtce crate's integration tests share: where the repository
//! is, and running the C compiler and Python on generated code.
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

/// Generates the demo mission's code in a language, with the readings it
/// is generated with for the tests.
///
/// # Arguments
///
/// * `lang` - `rust`, `c` or `python`.
///
/// # Returns
///
/// The code.
///
/// # Panics
///
/// If tcs-xtce fails. It is the crate's binary, so only the crate's own
/// integration tests can call this.
pub fn generate_demo(lang: &str) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_tcs-xtce"))
        .arg(demo())
        .args(["-", "--lang", lang, "--resolve-open"])
        .arg(demo_readings())
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{lang}: {err}");
    String::from_utf8(out.stdout).unwrap()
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

/// Says whether a compiler is GCC, whose warnings need more than a
/// syntax check to be found.
///
/// # Arguments
///
/// * `cc` - The compiler's command, `cc` or `c++`.
///
/// # Returns
///
/// Whether it is GCC; false for clang, or if it doesn't run.
fn is_gcc(cc: &str) -> bool {
    Command::new(cc).arg("--version").output().is_ok_and(|o| {
        let v = String::from_utf8_lossy(&o.stdout);
        v.contains("Free Software Foundation") && !v.contains("clang")
    })
}

/// Gives the compiler arguments that find every warning in a generated
/// header's functions, without linking. GCC warns of a value used
/// uninitialized (-Wuninitialized) only from its optimizer, which
/// -fsyntax-only never runs, and only in functions it keeps, which leaves
/// out every static inline function nothing calls: so GCC compiles at
/// -O1, as the conformance suite does, keeping those functions. Clang
/// gives these warnings while it parses, and has no
/// -fkeep-inline-functions, so it checks the syntax alone.
///
/// # Arguments
///
/// * `cc` - The compiler's command, `cc` or `c++`.
///
/// # Returns
///
/// The arguments.
fn analysis_args(cc: &str) -> &'static [&'static str] {
    if is_gcc(cc) {
        &["-O1", "-fkeep-inline-functions", "-c", "-o", "/dev/null"]
    } else {
        &["-fsyntax-only"]
    }
}

/// Checks that a generated header compiles without warnings, every
/// function in it analysed, even those nothing calls.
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
            .args(analysis_args(cc))
            .arg(&include)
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

/// Compiles a C program on a generated header, without warnings, and runs
/// it.
///
/// # Arguments
///
/// * `code` - The header, included as `sat.h` with `SAT_HOOKS` defined.
/// * `main` - The program's `main` function, and anything before it.
///
/// # Returns
///
/// What the program printed, or `None` if there is no `cc` to compile it.
///
/// # Panics
///
/// If the compiler fails or warns, the program fails, or libtcsxtce, the
/// packet runtime it links, isn't built.
pub fn run_c(code: &str, main: &str) -> Option<String> {
    if !have_cc() {
        eprintln!("no cc: not run");
        return None;
    }
    let lib = top().join("cpp/build/libtcsxtce.a");
    assert!(
        lib.exists(),
        "{} is not built: run make c-runtime at the top of the repository",
        lib.display()
    );
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("sat.h"), code).unwrap();
    let src = d.path().join("main.c");
    let text = format!(
        "#include <stdio.h>\n#define SAT_HOOKS\n#include \"sat.h\"\n{main}"
    );
    std::fs::write(&src, text).unwrap();
    let exe = d.path().join("main");
    let include = format!("-I{}", top().join("cpp/include").display());
    let out = Command::new("cc")
        .args(["-std=c11", "-Wall", "-Wextra", "-Werror", &include])
        .arg(&src)
        .arg(&lib)
        .arg("-lm")
        .arg("-o")
        .arg(&exe)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let out = Command::new(&exe).output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    Some(String::from_utf8(out.stdout).unwrap())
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
