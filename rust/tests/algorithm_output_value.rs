//! Tests of `--resolve-open algorithm-output-value` (undefined 100):
//! whether the value an algorithm computes is its output parameter's raw
//! or engineering value, where the two differ. An output of a calibrated
//! integer or float type, or, under `algorithm-output:typed`, of an
//! enumeration, is refused by default; under `engineering` it is the value
//! computed, an enumeration then refused; under `raw` its type's
//! calibrator gives its value. The Makefile generates the Rust of
//! `tests/mission/algorithm-output-value.xtce`; its C and Python are
//! generated here.

mod support;

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

#[path = "mission/algorithm_output_value_typed_raw.rs"]
mod typed_raw;

#[path = "mission/algorithm_output_value_double_raw.rs"]
mod double_raw;

#[path = "mission/algorithm_output_value_double_eng.rs"]
mod double_eng;

use std::process::Command;
use tcsxtce::packet::Packet;
use tcsxtce_parse::dynxtce::numbered;
use tcsxtce_parse::dynxtce::{self, Resolutions};
use tcsxtce_parse::setting::Spelling;

/// The values of X each test decodes.
const XS: [u8; 4] = [1, 5, 10, 255];

/// The readings `algorithm-output:typed` with `raw`.
const TYPED_RAW: &str = "unlisted-enum:runtime-error,\
                         calibrated-rounding:half-away,\
                         algorithm-output:typed,\
                         algorithm-output-value:raw";

/// The readings `algorithm-output:typed` with `engineering`.
const TYPED_ENG: &str = "unlisted-enum:runtime-error,\
                         calibrated-rounding:half-away,\
                         algorithm-output:typed,\
                         algorithm-output-value:engineering";

/// The readings `algorithm-output:double` with `raw`.
const DOUBLE_RAW: &str = "unlisted-enum:runtime-error,\
                          calibrated-rounding:half-away,\
                          algorithm-output:double,\
                          algorithm-output-value:raw";

/// The readings `algorithm-output:double` with `engineering`.
const DOUBLE_ENG: &str = "unlisted-enum:runtime-error,\
                          calibrated-rounding:half-away,\
                          algorithm-output:double,\
                          algorithm-output-value:engineering";

/// The outputs for each of [`XS`] under `typed` and `raw`: AoCal, X / 4
/// calibrated 10 + 2x and rounded half away from zero; AoMode, X / 4
/// rounded, OFF for 0 and ON for 1 to 2; AoCtx, X / 2 calibrated 3x, or
/// 1000 + x where X is 10; AoSpline, X through a spline from (0, 0) to
/// (4, 40), failing outside it; and AoPlain, X - 1, uncalibrated.
const WANT_TYPED_RAW: [&str; 4] = [
    "ao_cal=11, ao_mode=OFF, ao_ctx=1.5, ao_spline=10.0, ao_plain=0",
    "ao_cal=13, ao_mode=ON, ao_ctx=7.5, ao_spline=error(Calibration), \
     ao_plain=4",
    "ao_cal=15, ao_mode=error(InvalidValue), ao_ctx=1005.0, \
     ao_spline=error(Calibration), ao_plain=9",
    "ao_cal=138, ao_mode=error(InvalidValue), ao_ctx=382.5, \
     ao_spline=error(Calibration), ao_plain=254",
];

/// The outputs for each of [`XS`] under `typed` and `engineering`, of the
/// mission without AoMode, which that refuses: the values computed, AoCal
/// rounded half away from zero.
const WANT_TYPED_ENG: [&str; 4] = [
    "ao_cal=0, ao_ctx=0.5, ao_spline=1.0, ao_plain=0",
    "ao_cal=1, ao_ctx=2.5, ao_spline=5.0, ao_plain=4",
    "ao_cal=3, ao_ctx=5.0, ao_spline=10.0, ao_plain=9",
    "ao_cal=64, ao_ctx=127.5, ao_spline=255.0, ao_plain=254",
];

/// The outputs for each of [`XS`] under `double` and `raw`: the doubles
/// computed, those of calibrated types calibrated, unrounded.
const WANT_DOUBLE_RAW: [&str; 4] = [
    "ao_cal=10.5, ao_mode=0.25, ao_ctx=1.5, ao_spline=10.0, ao_plain=0.0",
    "ao_cal=12.5, ao_mode=1.25, ao_ctx=7.5, ao_spline=error(Calibration), \
     ao_plain=4.0",
    "ao_cal=15.0, ao_mode=2.5, ao_ctx=1005.0, ao_spline=error(Calibration), \
     ao_plain=9.0",
    "ao_cal=137.5, ao_mode=63.75, ao_ctx=382.5, \
     ao_spline=error(Calibration), ao_plain=254.0",
];

/// The outputs for each of [`XS`] under `double` and `engineering`: the
/// doubles computed.
const WANT_DOUBLE_ENG: [&str; 4] = [
    "ao_cal=0.25, ao_mode=0.25, ao_ctx=0.5, ao_spline=1.0, ao_plain=0.0",
    "ao_cal=1.25, ao_mode=1.25, ao_ctx=2.5, ao_spline=5.0, ao_plain=4.0",
    "ao_cal=2.5, ao_mode=2.5, ao_ctx=5.0, ao_spline=10.0, ao_plain=9.0",
    "ao_cal=63.75, ao_mode=63.75, ao_ctx=127.5, ao_spline=255.0, \
     ao_plain=254.0",
];

/// The mission's text.
///
/// # Returns
///
/// The document.
fn document() -> String {
    let path = support::top().join("tests/mission/algorithm-output-value.xtce");
    std::fs::read_to_string(path).unwrap()
}

/// The mission without its enumerated output, AoMode, which
/// `algorithm-output-value:engineering` refuses under
/// `algorithm-output:typed`.
///
/// # Returns
///
/// The document.
fn without_mode() -> String {
    let doc = document();
    let at = doc.find(r#"<MathAlgorithm name="MakeMode">"#).unwrap();
    let end = at + doc[at..].find("</MathAlgorithm>").unwrap();
    format!("{}{}", &doc[..at], &doc[end + "</MathAlgorithm>".len()..])
}

/// Runs tcs-xtce on a mission, writing the code to standard output.
///
/// # Arguments
///
/// * `doc`      - The mission's text.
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
fn generate(doc: &str, lang: &str, readings: &str) -> String {
    let d = tempfile::tempdir().unwrap();
    let mission = d.path().join("algorithm-output-value.xtce");
    std::fs::write(&mission, doc).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_tcs-xtce"))
        .arg(&mission)
        .args(["-", "--lang", lang, "--resolve-open", readings])
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{lang} {readings}: {err}");
    String::from_utf8(out.stdout).unwrap()
}

/// Reads a mission into the run-time codec and gives its outputs for
/// each of [`XS`].
///
/// # Arguments
///
/// * `doc`      - The mission's text.
/// * `readings` - The `--resolve-open` value.
///
/// # Returns
///
/// Each packet's outputs, as `name=value` joined by commas, each named
/// by the identifier generated code gives it, as the generated code's
/// are, rather than by the XTCE name the codec reports.
///
/// # Panics
///
/// If the mission can't be read or a packet unpacked.
fn runtime(doc: &str, readings: &str) -> Vec<String> {
    let r = Resolutions::parse([readings]).unwrap();
    let m = dynxtce::Mission::read_from_with(numbered([doc.as_bytes()]), &r)
        .unwrap_or_else(|e| panic!("{readings}: {e}"));
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut scratch = m.scratch();
    let idents = xtce::generated_idents(&m);
    XS.iter()
        .map(|x| {
            m.unpack(p, &[*x], &mut scratch).unwrap();
            let mut got = Vec::new();
            m.derived(&scratch, |n, d| got.push(format!("{}={d}", idents[n])))
                .unwrap();
            got.join(", ")
        })
        .collect()
}

/// Gives the outputs, in the generated Python, of each of [`XS`].
///
/// # Arguments
///
/// * `doc`      - The mission's text.
/// * `readings` - The `--resolve-open` value.
///
/// # Returns
///
/// Each packet's outputs, as `name=value` joined by commas, or `None` if
/// there is no `python3`.
fn in_python(doc: &str, readings: &str) -> Option<Vec<String>> {
    let script = format!(
        r#"import sat
pk = sat.pk


def text(v):
    if isinstance(v, pk.PacketError):
        return f"error({{v.kind}})"
    if isinstance(v, float):
        return pk.describe_float(v)
    return str(v)


for x in {XS:?}:
    outs = sat.P.decode(bytes([x])).algorithms()
    print(", ".join(f"{{n}}={{text(v)}}" for n, v in outs))
"#
    );
    let code = generate(doc, "python", readings);
    let out = support::run_python(&code, &script)?;
    Some(out.lines().map(String::from).collect())
}

/// Reads a document into the run-time codec, which must refuse it.
///
/// # Arguments
///
/// * `text`     - The document.
/// * `readings` - The `--resolve-open` value.
///
/// # Returns
///
/// Why it is refused.
///
/// # Panics
///
/// If it is read, or refused other than as unsupported.
fn refused(text: &str, readings: &str) -> String {
    let r = Resolutions::parse([readings]).unwrap();
    match dynxtce::Mission::read_from_with(numbered([text.as_bytes()]), &r) {
        Ok(_) => panic!("{readings}: read"),
        Err(e) => {
            // A library caller is told of the library's settings, and the
            // tcs-xtce program of its options.
            let lib = e.to_string();
            assert!(!lib.contains("--resolve-open"), "{readings}: {lib}");
            let m = e.render(Spelling::CommandLine);
            assert!(m.contains("unsupported"), "{readings}: {m}");
            m
        }
    }
}

/// Gives the strings a list of outputs describes, as `Vec<String>`.
///
/// # Arguments
///
/// * `want` - The outputs.
///
/// # Returns
///
/// The same, owned.
fn owned(want: &[&str]) -> Vec<String> {
    want.iter().map(|s| s.to_string()).collect()
}

#[test]
fn the_generated_rust_takes_outputs_as_its_readings_say() {
    for (i, x) in XS.iter().enumerate() {
        let got = typed_raw::P::decode(&[*x]).unwrap().algorithms().unwrap();
        assert_eq!(got.to_string(), WANT_TYPED_RAW[i], "{x}, typed, raw");
        let got = double_raw::P::decode(&[*x]).unwrap().algorithms().unwrap();
        assert_eq!(got.to_string(), WANT_DOUBLE_RAW[i], "{x}, double, raw");
        let got = double_eng::P::decode(&[*x]).unwrap().algorithms().unwrap();
        assert_eq!(
            got.to_string(),
            WANT_DOUBLE_ENG[i],
            "{x}, double, engineering"
        );
    }
}

#[test]
fn the_runtime_codec_takes_outputs_as_its_readings_say() {
    assert_eq!(runtime(&document(), TYPED_RAW), owned(&WANT_TYPED_RAW));
    assert_eq!(runtime(&without_mode(), TYPED_ENG), owned(&WANT_TYPED_ENG));
    assert_eq!(runtime(&document(), DOUBLE_RAW), owned(&WANT_DOUBLE_RAW));
    assert_eq!(runtime(&document(), DOUBLE_ENG), owned(&WANT_DOUBLE_ENG));
}

#[test]
fn the_generated_python_takes_outputs_as_its_readings_say() {
    for (doc, readings, want) in [
        (document(), TYPED_RAW, WANT_TYPED_RAW),
        (without_mode(), TYPED_ENG, WANT_TYPED_ENG),
        (document(), DOUBLE_RAW, WANT_DOUBLE_RAW),
        (document(), DOUBLE_ENG, WANT_DOUBLE_ENG),
    ] {
        if let Some(got) = in_python(&doc, readings) {
            assert_eq!(got, owned(&want), "{readings}");
        }
    }
}

#[test]
fn the_generated_c_calibrates_under_raw_and_compiles() {
    for (doc, readings, raw) in [
        (document(), TYPED_RAW, true),
        (without_mode(), TYPED_ENG, false),
        (document(), DOUBLE_RAW, true),
        (document(), DOUBLE_ENG, false),
    ] {
        let code = generate(&doc, "c", readings);
        for call in ["P_output0(", "xtce_pk_output_uncalibrated("] {
            assert_eq!(code.contains(call), raw, "{readings}: {call}");
        }
        if support::have_cc() {
            support::assert_compiles(&code, &["c", "c++"]);
        }
    }
}

#[test]
fn outputs_whose_raw_and_engineering_values_differ_are_refused() {
    let doc = document();
    for readings in [
        "unlisted-enum:runtime-error,\
         calibrated-rounding:half-away,algorithm-output:typed",
        "unlisted-enum:runtime-error,\
         calibrated-rounding:half-away,algorithm-output:double",
    ] {
        let why = refused(&doc, readings);
        assert!(
            why.contains("algorithm-output-value:reject rejects it"),
            "{why}"
        );
        assert!(why.contains("(undefined 100)"), "{why}");
        for alg in ["MakeCal", "MakeCtx", "MakeSpline"] {
            assert!(why.contains(alg), "{readings}: {alg}: {why}");
        }
        // An enumeration's raw and engineering values differ only where
        // it is made a value of its type.
        let typed = readings.ends_with("typed");
        assert_eq!(why.contains("MakeMode"), typed, "{readings}: {why}");
        assert!(!why.contains("MakePlain"), "{why}");
    }
    let readings = "unlisted-enum:runtime-error,\
                    calibrated-rounding:half-away,algorithm-output:typed";
    let why = refused(&doc, readings);
    assert!(
        why.contains("/Sat/AoCal is of type /Sat/Cal, whose calibrator"),
        "{why}"
    );
    assert!(
        why.contains("/Sat/AoMode is of type /Sat/Mode, an enumeration"),
        "{why}"
    );
    match xtce::try_compile_with(
        &[&doc],
        &xtce::Options::resolving(
            "unlisted-enum:runtime-error,\
             calibrated-rounding:half-away,algorithm-output:double,\
             algorithm-output-value:tcsxtce-0",
        ),
    ) {
        Ok(_) => {}
        Err(e) => panic!("algorithm-output-value:tcsxtce-0: {e}"),
    }
}

#[test]
fn a_calibrated_float_output_is_refused_by_default() {
    // A float's output is the double under both readings of
    // algorithm-output, and still raw or engineering where it is
    // calibrated.
    let doc = document();
    let at = doc.find("<AlgorithmSet>").unwrap() + "<AlgorithmSet>".len();
    let end = doc.find("</AlgorithmSet>").unwrap();
    let ctx = doc.find(r#"<MathAlgorithm name="MakeCtx">"#).unwrap();
    let ctx_end = ctx + doc[ctx..].find("</MathAlgorithm>").unwrap();
    let only = format!(
        "{}{}</MathAlgorithm>{}",
        &doc[..at],
        &doc[ctx..ctx_end],
        &doc[end..]
    );
    xtce::assert_default_rejects(&only, "algorithm-output-value");
}

#[test]
fn an_enumeration_output_is_refused_under_engineering() {
    let why = refused(&document(), TYPED_ENG);
    assert!(
        why.contains("/Sat/AoMode is of type /Sat/Mode, an enumeration"),
        "{why}"
    );
    assert!(
        why.contains("with --resolve-open algorithm-output-value:raw"),
        "{why}"
    );
    assert!(!why.contains("MakeCal"), "{why}");
}
