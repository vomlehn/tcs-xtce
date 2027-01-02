//! What the tcs-xtce crate's integration tests share: where the repository
//! is, running the C compiler and Python on generated code, running the
//! command line on a document of any XTCE version, and decoding and
//! encoding a table of packet cases in the generated Rust, C and Python
//! and the run-time codec, printing each the same way.
//!
//! Each test file that uses it says `mod support;`, and not every one uses
//! all of it.
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::Command;
use tcsxtce::packet::Packet;
use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{self, Datum};

/// The reader of the demo mission's readings, shared with tcsxtce-parse's
/// tests.
#[path = "../../tcsxtce-parse/tests/demo/reader.rs"]
mod demo_reader;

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
    demo_reader::read(&top().join("tests/mission/demo-resolve-open"))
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

/// Turns bytes into hexadecimal text.
///
/// # Arguments
///
/// * `b` - The bytes.
///
/// # Returns
///
/// Two lower-case hex digits for each.
pub fn hex_of(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// Reads a document of the shared test missions.
///
/// # Arguments
///
/// * `file` - Its file name, in `tests/mission` at the top of the
///            repository.
///
/// # Returns
///
/// The document's text.
///
/// # Panics
///
/// If it can't be read.
pub fn mission_text(file: &str) -> String {
    std::fs::read_to_string(top().join("tests/mission").join(file)).unwrap()
}

/// Shows a packet case's values as the case tables print them, as
/// [`rust_line`], [`codec_line`] and [`PY_CASES`] do.
///
/// # Arguments
///
/// * `values` - The values, each absent one `None`.
///
/// # Returns
///
/// Them, separated by spaces, absent ones as `-`.
pub fn shown(values: &[Option<u8>]) -> String {
    values
        .iter()
        .map(|v| v.map_or("-".to_string(), |v| v.to_string()))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Decodes a case's bytes with a generated Rust packet type and encodes
/// the value the case gives.
///
/// # Arguments
///
/// * `hex`    - The bytes, as hex.
/// * `value`  - The packet the case's values make.
/// * `values` - Gives a decoded packet's values.
///
/// # Returns
///
/// The line: the values decoded, as [`shown`] shows them, or the kind of
/// the failure; a space; and the bytes encoding gives, as hex, or the
/// kind of the failure.
pub fn rust_line<P: Packet>(
    hex: &str,
    value: &P,
    values: impl Fn(&P) -> Vec<Option<u8>>,
) -> String {
    let decoded = match P::decode(&unhex(hex)) {
        Ok(p) => shown(&values(&p)),
        Err(e) => e.kind().to_string(),
    };
    let encoded = match value.to_bytes() {
        Ok(b) => hex_of(&b),
        Err(e) => e.kind().to_string(),
    };
    format!("{decoded} {encoded}")
}

/// Decodes a case's bytes with the run-time codec and encodes the values
/// it gives, printing as [`rust_line`] does.
///
/// # Arguments
///
/// * `m`      - The mission.
/// * `path`   - The container's path, as `/Demo/Outer`.
/// * `names`  - Its entries' names, in the order of the values.
/// * `hex`    - The bytes, as hex.
/// * `values` - The case's values, each absent one `None`.
///
/// # Returns
///
/// The line.
///
/// # Panics
///
/// If the container or an entry isn't found, a value decoded isn't an
/// integer of 8 bits, or the codec fails other than on the packet.
pub fn codec_line(
    m: &dynxtce::Mission,
    path: &str,
    names: &[&str],
    hex: &str,
    values: &[Option<u8>],
) -> String {
    let node = m.container(m.top(), path).unwrap();
    let mut scratch = m.scratch();
    let decoded = match m.unpack(node, &unhex(hex), &mut scratch) {
        Ok(_) => {
            let mut store = m.store();
            store.commit(&scratch).unwrap();
            let got: Vec<Option<u8>> = names
                .iter()
                .map(|n| match store.get(m.entry(node, n).unwrap()) {
                    Some(Datum::Int(v)) => Some(u8::try_from(v).unwrap()),
                    None => None,
                    Some(d) => panic!("{path}: {n} is {d:?}"),
                })
                .collect();
            shown(&got)
        }
        Err(dynxtce::RunError::Packet(e)) => e.kind().to_string(),
        Err(e) => panic!("{path} {hex}: {e}"),
    };
    let mut store = m.store();
    for (n, v) in names.iter().zip(values) {
        if let Some(v) = v {
            let slot = m.entry(node, n).unwrap();
            store.set(slot, Datum::Int(i128::from(*v))).unwrap();
        }
    }
    let mut out = Buffer::with_capacity(16);
    let encoded = match m.pack(node, &store, &mut out) {
        Ok(b) => hex_of(b),
        Err(dynxtce::RunError::Packet(e)) => e.kind().to_string(),
        Err(e) => panic!("{path} {hex}: {e}"),
    };
    format!("{decoded} {encoded}")
}

/// Writes packet cases as a Python list `CASES` of (container, hex,
/// values), for [`PY_CASES`].
///
/// # Arguments
///
/// * `cases` - Each case's container name, bytes as hex, and values,
///             each absent one `None`.
///
/// # Returns
///
/// The assignment to `CASES`.
pub fn python_cases<'a>(
    cases: impl IntoIterator<Item = (&'a str, &'a str, &'a [Option<u8>])>,
) -> String {
    let rows: Vec<String> = cases
        .into_iter()
        .map(|(name, hex, values)| {
            let v: Vec<String> = values
                .iter()
                .map(|v| v.map_or("None".to_string(), |v| v.to_string()))
                .collect();
            format!("({name:?}, {hex:?}, [{}])", v.join(", "))
        })
        .collect();
    format!("CASES = [{}]\n", rows.join(", "))
}

/// The Python that decodes each packet case with the generated module
/// `sat` and encodes the value it gives, printing as [`rust_line`] does.
/// `FIELDS`, a dict of each container's Python field names in the order
/// of the values, and `CASES`, as [`python_cases`] writes it, are put
/// before it.
pub const PY_CASES: &str = r#"import sat
from tcsxtce import packet as pk
for name, hexs, values in CASES:
    cls = getattr(sat, name)
    fields = FIELDS[name]
    try:
        p = cls.decode(bytes.fromhex(hexs))
        got = [getattr(p, f) for f in fields]
        decoded = " ".join("-" if v is None else str(v) for v in got)
    except pk.PacketError as e:
        decoded = e.kind
    try:
        encoded = cls(**dict(zip(fields, values))).to_bytes().hex()
    except pk.PacketError as e:
        encoded = e.kind
    print(decoded, encoded)
"#;

/// C that prints bytes as lower-case hex, then a newline, for a test's
/// program to put before its own code.
pub const C_BYTES: &str = r#"
static void bytes(const uint8_t *buf, size_t len)
{
	size_t i;
	for (i = 0; i < len; i++)
		printf("%02x", (unsigned)buf[i]);
	printf("\n");
}
"#;

/// C that prints an optional value, a space before it, as [`shown`]
/// shows it: the value, or `-` where it is absent.
pub const C_OPT: &str = r#"
static void opt(bool has, unsigned v)
{
	if (has)
		printf(" %u", v);
	else
		printf(" -");
}
"#;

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
/// refused, with no reading to offer, the reading ignore gone, and the
/// default order, which says nothing 1.3 doesn't, read as the 1.3
/// document without it.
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
    refused(&ordered(ns, lsb), &with(&[]), "container-order", &[]);
    let (status, _, err) =
        cli(&ordered(ns, lsb), &with(&["container-order:ignore"]));
    assert_ne!(status, 0, "{err}");
    assert!(
        err.contains("container-order has no resolution 'ignore'"),
        "{err}"
    );
    // The default order says nothing 1.3 doesn't.
    let o = with(&[]);
    let (_, want, _) = cli(&ordered(NS13, ""), &o);
    let (status, out, err) =
        cli(&ordered(ns, r#" bitOrder="mostSignificantBitFirst""#), &o);
    assert_eq!(status, 0, "{err}");
    assert_eq!(out, want);
}
