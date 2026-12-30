//! Tests of `--resolve-open undefined-arithmetic` (undefined 47): an
//! operation that XTCE leaves undefined, such as `/` by 0, fails the value
//! it gives under `runtime-error`, the default, and gives its
//! floating-point result under `float-result`. The Makefile generates the
//! Rust of `tests/mission/undefined-arithmetic.xtce` both ways; its Python
//! is generated here.

mod support;

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

#[path = "mission/undefined_arithmetic_fail.rs"]
mod fail;

#[path = "mission/undefined_arithmetic_float.rs"]
mod float;

use std::process::Command;
use tcsxtce::packet::{Packet, PacketError};
use tcsxtce_parse::dynxtce::numbered;
use tcsxtce_parse::dynxtce::{self, Resolutions};

/// The packets whose outputs are checked: X and Y.
const PACKETS: [[u8; 2]; 3] = [[4, 4], [0, 4], [1, 4]];

/// The readings `runtime-error` takes, with the elementary functions
/// allowed.
const FAIL: &str = "calibration-precision:libm,calibrator-this:raw,\
     calibrated-rounding:half-away,\
     undefined-arithmetic:runtime-error";

/// The readings `float-result` takes.
const FLOAT: &str = "calibration-precision:libm,calibrator-this:raw,\
     calibrated-rounding:half-away,\
     undefined-arithmetic:float-result";

/// The outputs of each of [`PACKETS`] under `runtime-error`: Ratio, 8 /
/// X, fails where X is 0; Log, ln(X - 1), where X is 0 or 1.
const WANT_FAIL: [&str; 3] = [
    "ratio=2.0, log=1.0986122886681096",
    "ratio=error(Undefined), log=error(Undefined)",
    "ratio=8.0, log=error(Undefined)",
];

/// The outputs of each of [`PACKETS`] under `float-result`: an infinity
/// for 8 / 0 and ln(0), NaN for ln(-1).
const WANT_FLOAT: [&str; 3] = [
    "ratio=2.0, log=1.0986122886681096",
    "ratio=INF, log=NaN",
    "ratio=8.0, log=-INF",
];

/// What fails when Y is 0, under `runtime-error`.
const WHY: &str = "/ with a divisor, x2, of 0";

/// The mission's text.
///
/// # Returns
///
/// The document.
fn document() -> String {
    let path = support::top().join("tests/mission/undefined-arithmetic.xtce");
    std::fs::read_to_string(path).unwrap()
}

/// Runs tcs-xtce on the mission, writing the code to standard output.
///
/// # Arguments
///
/// * `lang`     - The language: `c` or `python`.
/// * `readings` - The `--resolve-open` value.
///
/// # Returns
///
/// The code.
///
/// # Panics
///
/// If tcs-xtce fails.
fn generate(lang: &str, readings: &str) -> String {
    let d = tempfile::tempdir().unwrap();
    let mission = d.path().join("undefined-arithmetic.xtce");
    std::fs::write(&mission, document()).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_tcs-xtce"))
        .arg(&mission)
        .args(["-", "--lang", lang, "--resolve-open", readings])
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{lang} {readings}: {err}");
    String::from_utf8(out.stdout).unwrap()
}

/// Reads the mission into the run-time codec.
///
/// # Arguments
///
/// * `readings` - The `--resolve-open` value.
///
/// # Returns
///
/// The mission.
fn mission(readings: &str) -> dynxtce::Mission {
    let r = Resolutions::parse([readings]).unwrap();
    let doc = document();
    dynxtce::Mission::read_from_with(numbered([doc.as_bytes()]), &r)
        .unwrap_or_else(|e| panic!("{readings}: {e}"))
}

/// Gives the run-time codec's outputs for each of [`PACKETS`].
///
/// # Arguments
///
/// * `readings` - The `--resolve-open` value.
///
/// # Returns
///
/// Each packet's outputs, as `name=value` joined by commas, each named
/// by the identifier generated code gives it, as the generated code's
/// are, rather than by the XTCE name the codec reports.
fn runtime(readings: &str) -> Vec<String> {
    let m = mission(readings);
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut scratch = m.scratch();
    let idents = xtce::generated_idents(&m);
    PACKETS
        .iter()
        .map(|x| {
            m.unpack(p, x, &mut scratch).unwrap();
            let mut got = Vec::new();
            m.derived(&scratch, |n, d| got.push(format!("{}={d}", idents[n])))
                .unwrap();
            got.join(", ")
        })
        .collect()
}

/// Gives what the generated Python makes of each of [`PACKETS`], and of
/// a packet whose Y is 0.
///
/// # Arguments
///
/// * `readings` - The `--resolve-open` value.
///
/// # Returns
///
/// Each packet's outputs, as `name=value` joined by commas, and then Q
/// of the packet whose Y is 0, or the error decoding it raised; `None` if
/// there is no `python3`.
fn in_python(readings: &str) -> Option<Vec<String>> {
    let script = format!(
        r#"import sat
pk = sat.pk


def text(v):
    if isinstance(v, pk.PacketError):
        return f"error({{v.kind}})"
    if isinstance(v, float):
        return pk.describe_float(v)
    return str(v)


for x in {PACKETS:?}:
    outs = sat.P.decode(bytes(x)).algorithms()
    print(", ".join(f"{{n}}={{text(v)}}" for n, v in outs))
try:
    print(text(sat.P.decode(bytes([4, 0])).q))
except pk.PacketError as e:
    print(e.kind, e.what[1])
"#
    );
    let code = generate("python", readings);
    let out = support::run_python(&code, &script)?;
    Some(out.lines().map(String::from).collect())
}

/// Gives the strings a list describes, owned, followed by one more.
///
/// # Arguments
///
/// * `want` - The strings.
/// * `last` - The one more.
///
/// # Returns
///
/// The strings.
fn owned(want: &[&str], last: &str) -> Vec<String> {
    let mut v: Vec<String> = want.iter().map(|s| s.to_string()).collect();
    v.push(last.into());
    v
}

#[test]
fn the_generated_rust_fails_or_gives_the_float_result() {
    for (i, x) in PACKETS.iter().enumerate() {
        let got = fail::P::decode(x).unwrap().algorithms().unwrap();
        assert_eq!(got.to_string(), WANT_FAIL[i], "{x:?}, runtime-error");
        let got = float::P::decode(x).unwrap().algorithms().unwrap();
        assert_eq!(got.to_string(), WANT_FLOAT[i], "{x:?}, float-result");
    }
    let e = fail::P::decode(&[4, 0]).unwrap_err();
    assert_eq!(
        e,
        PacketError::Undefined {
            field: "Q",
            operation: WHY
        }
    );
    let q = float::P::decode(&[4, 0]).unwrap().q;
    assert_eq!(q, f64::INFINITY);
}

#[test]
fn the_runtime_codec_fails_or_gives_the_float_result() {
    assert_eq!(runtime(FAIL), owned(&WANT_FAIL, "")[..3].to_vec());
    assert_eq!(runtime(FLOAT), owned(&WANT_FLOAT, "")[..3].to_vec());
    let m = mission(FAIL);
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut scratch = m.scratch();
    let e = m.unpack(p, &[4, 0], &mut scratch).unwrap_err();
    let text = m.describe(&e);
    assert!(text.contains(WHY), "{text}");
    assert!(text.contains("undefined-arithmetic:float-result"), "{text}");
    let m = mission(FLOAT);
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut scratch = m.scratch();
    let got = m.unpack(p, &[4, 0], &mut scratch);
    assert!(got.is_ok(), "{:?}", got.err().map(|e| m.describe(&e)));
}

#[test]
fn the_generated_python_fails_or_gives_the_float_result() {
    if let Some(got) = in_python(FAIL) {
        assert_eq!(got, owned(&WANT_FAIL, &format!("Undefined {WHY}")));
    }
    if let Some(got) = in_python(FLOAT) {
        assert_eq!(got, owned(&WANT_FLOAT, "INF"));
    }
}

#[test]
fn the_generated_c_checks_each_operation_only_under_runtime_error() {
    for (readings, checked) in [(FAIL, true), (FLOAT, false)] {
        let code = generate("c", readings);
        for call in ["xtce_pk_math_defined(", "xtce_pk_output_undefined("] {
            assert_eq!(code.contains(call), checked, "{readings}: {call}");
        }
        if support::have_cc() {
            support::assert_compiles(&code, &["c", "c++"]);
        }
    }
}
