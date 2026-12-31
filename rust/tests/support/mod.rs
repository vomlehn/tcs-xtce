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
/// the files of `tests/mission/demo-resolve-open/`, one an issue, which
/// the Makefile reads too: every `*.txt` file there, in the order of
/// their names, lines starting with `#` and empty lines left out.
///
/// # Returns
///
/// The readings, separated by commas.
///
/// # Panics
///
/// If the directory or a file in it can't be read.
pub fn demo_readings() -> String {
    let dir = top().join("tests/mission/demo-resolve-open");
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
        .expect("the demo's readings")
        .map(|e| e.expect("the demo's readings").path())
        .filter(|p| p.extension().is_some_and(|x| x == "txt"))
        .collect();
    files.sort();
    let mut out = Vec::new();
    for f in files {
        let text = std::fs::read_to_string(f).expect("a demo reading");
        out.extend(
            text.lines()
                .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
                .map(str::to_owned),
        );
    }
    out.join(",")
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

/// The namespace of XTCE 1.1, which tcs-xtce refuses.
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

/// A telemetry packet whose container's BinaryEncoding has attributes.
///
/// # Arguments
///
/// * `ns`    - The namespace of the document's version.
/// * `order` - The BinaryEncoding's attributes, written out.
///
/// # Returns
///
/// The document.
fn ordered(ns: &str, order: &str) -> String {
    doc(
        ns,
        &format!(
            r#" <TelemetryMetaData>
  <ParameterTypeSet>
   <IntegerParameterType name="U8" signed="false">
    <IntegerDataEncoding sizeInBits="8"/>
   </IntegerParameterType>
  </ParameterTypeSet>
  <ParameterSet>
   <Parameter name="n" parameterTypeRef="U8"/>
  </ParameterSet>
  <ContainerSet>
   <SequenceContainer name="Packet">
    <BinaryEncoding{order}>
     <SizeInBits><FixedValue>8</FixedValue></SizeInBits>
    </BinaryEncoding>
    <EntryList>
     <ParameterRefEntry parameterRef="n"/>
    </EntryList>
   </SequenceContainer>
  </ContainerSet>
 </TelemetryMetaData>"#
        ),
    )
}

/// Checks a container's own bit order in an older version's document:
/// refused by default, offering ignore, and under ignore read as the 1.3
/// document without it, left out with a note that counts it, or listed
/// under --list-dropped.
///
/// # Arguments
///
/// * `ns`   - The namespace of the older version, 1.2's.
/// * `also` - Readings its version's other points need, each as
///            `ISSUE:RESOLUTION`.
pub fn container_order(ns: &str, also: &[&str]) {
    let lsb = r#" bitOrder="leastSignificantBitFirst""#;
    let with = |extra: &[&str]| -> Vec<String> {
        let mut o = vec!["--dump-containers".to_string()];
        for r in also.iter().chain(extra) {
            o.push("--resolve-open".to_string());
            o.push((*r).to_string());
        }
        o
    };
    refused(
        &ordered(ns, lsb),
        &with(&[]),
        "container-order",
        &["ignore"],
    );
    let o = with(&["container-order:ignore"]);
    let (status, out, err) = cli(&ordered(ns, lsb), &o);
    assert_eq!(status, 0, "{err}");
    let (_, want, _) = cli(&ordered(NS13, ""), &o);
    assert_eq!(out, want);
    assert!(
        err.contains("note: 1 descriptive item of this XTCE"),
        "{err}"
    );
    assert!(err.contains("--list-dropped"), "{err}");
    let mut listed = o.clone();
    listed.push("--list-dropped".to_string());
    let (status, _, err) = cli(&ordered(ns, lsb), &listed);
    assert_eq!(status, 0, "{err}");
    assert!(err.contains("left out: "), "{err}");
    assert!(err.contains("leastSignificantBitFirst"), "{err}");
    // The default order says nothing 1.3 doesn't.
    let (status, out, err) =
        cli(&ordered(ns, r#" bitOrder="mostSignificantBitFirst""#), &o);
    assert_eq!(status, 0, "{err}");
    assert_eq!(out, want);
}
