//! Tests of `--resolve-open algorithm-output` (undefined 48): an
//! algorithm's output of an integer, enumerated or boolean type refused,
//! given as the double the algorithm computes, or made a value of its
//! type, in the generated Rust, Python and C and in the run-time codec.
//! The Makefile generates the Rust of `tests/mission/algorithm-output.xtce`
//! rounding towards zero (`calibrated-rounding:half-up`), half away from
//! zero (`calibrated-rounding:half-away`) and half to even
//! (`calibrated-rounding:half-even`); its C and Python are generated here.

mod support;

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

#[path = "mission/algorithm_output_trunc.rs"]
mod trunc;

#[path = "mission/algorithm_output_half_away.rs"]
mod half_away;

#[path = "mission/algorithm_output_half_even.rs"]
mod half_even;

use std::process::Command;
use tcsxtce::packet::Packet;
use tcsxtce_parse::dynxtce::numbered;
use tcsxtce_parse::dynxtce::{self, Resolutions};
use tcsxtce_parse::setting::Spelling;

/// The readings the mission is read with besides `calibrated-rounding`: its
/// outputs typed, Ranged's ValidRange read as tcs-xtce 0 read it
/// (contradictory 34), its booleans true or false (ambiguous 22), and
/// AoMode's value its raw value, which a label lists (undefined 100).
const TYPED: &str = "algorithm-output:typed,valid-range:runtime-error,\
                     boolean-value:boolean,algorithm-output-value:raw";

/// The readings the mission is read with for its outputs as doubles:
/// Ranged, a type no packet lays out under them but checked all the same,
/// has its ValidRange read as tcs-xtce 0 read it (contradictory 34).
const DOUBLE_READINGS: &str =
    "algorithm-output:double,valid-range:runtime-error";

/// The values of X each test decodes.
const XS: [u8; 5] = [1, 5, 10, 101, 255];

/// What the outputs are for each of [`XS`], rounding towards zero:
/// AoSmall, X / 2 - 3, in -64 to 63; AoRanged, X / 2, in 0 to 50; AoMode,
/// X / 4, OFF for 0 and ON for 1 to 2; AoFlag, X - 1, true unless 0; and
/// AoHalf, X / 2, a double.
const TRUNC: [&str; 5] = [
    "ao_small=-2, ao_ranged=0, ao_mode=OFF, ao_flag=false, ao_half=0.5",
    "ao_small=0, ao_ranged=2, ao_mode=ON, ao_flag=true, ao_half=2.5",
    "ao_small=2, ao_ranged=5, ao_mode=ON, ao_flag=true, ao_half=5.0",
    "ao_small=47, ao_ranged=50, ao_mode=error(InvalidValue), ao_flag=true, \
     ao_half=50.5",
    "ao_small=error(OutOfRange), ao_ranged=error(OutOfRange), \
     ao_mode=error(InvalidValue), ao_flag=true, ao_half=127.5",
];

/// What the outputs are for each of [`XS`], rounding half away from zero.
const HALF_AWAY: [&str; 5] = [
    "ao_small=-3, ao_ranged=1, ao_mode=OFF, ao_flag=false, ao_half=0.5",
    "ao_small=-1, ao_ranged=3, ao_mode=ON, ao_flag=true, ao_half=2.5",
    "ao_small=2, ao_ranged=5, ao_mode=error(InvalidValue), ao_flag=true, \
     ao_half=5.0",
    "ao_small=48, ao_ranged=error(OutOfRange), ao_mode=error(InvalidValue), \
     ao_flag=true, ao_half=50.5",
    "ao_small=error(OutOfRange), ao_ranged=error(OutOfRange), \
     ao_mode=error(InvalidValue), ao_flag=true, ao_half=127.5",
];

/// What the outputs are for each of [`XS`], rounding half to even.
const HALF_EVEN: [&str; 5] = [
    TRUNC[0],
    TRUNC[1],
    TRUNC[2],
    "ao_small=48, ao_ranged=50, ao_mode=error(InvalidValue), ao_flag=true, \
     ao_half=50.5",
    TRUNC[4],
];

/// What the outputs are for each of [`XS`] under
/// `algorithm-output:double`: the doubles the algorithms compute.
const DOUBLE: [&str; 5] = [
    "ao_small=-2.5, ao_ranged=0.5, ao_mode=0.25, ao_flag=0.0, ao_half=0.5",
    "ao_small=-0.5, ao_ranged=2.5, ao_mode=1.25, ao_flag=4.0, ao_half=2.5",
    "ao_small=2.0, ao_ranged=5.0, ao_mode=2.5, ao_flag=9.0, ao_half=5.0",
    "ao_small=47.5, ao_ranged=50.5, ao_mode=25.25, ao_flag=100.0, \
     ao_half=50.5",
    "ao_small=124.5, ao_ranged=127.5, ao_mode=63.75, ao_flag=254.0, \
     ao_half=127.5",
];

/// The mission's text.
///
/// # Returns
///
/// The document.
fn document() -> String {
    let path = support::top().join("tests/mission/algorithm-output.xtce");
    std::fs::read_to_string(path).unwrap()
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
    let mission = d.path().join("algorithm-output.xtce");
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
    if isinstance(v, bool):
        return "true" if v else "false"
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

#[test]
fn the_generated_rust_gives_outputs_of_their_types() {
    for (x, (t, h)) in XS.iter().zip(TRUNC.iter().zip(HALF_AWAY)) {
        let got = trunc::P::decode(&[*x]).unwrap().algorithms().unwrap();
        assert_eq!(got.to_string(), *t, "{x}, calibrated-rounding:half-up");
        let got = half_away::P::decode(&[*x]).unwrap().algorithms().unwrap();
        assert_eq!(got.to_string(), h, "{x}, calibrated-rounding:half-away");
    }
    for (x, e) in XS.iter().zip(HALF_EVEN) {
        let got = half_even::P::decode(&[*x]).unwrap().algorithms().unwrap();
        assert_eq!(got.to_string(), e, "{x}, calibrated-rounding:half-even");
    }
}

#[test]
fn the_runtime_codec_gives_outputs_of_their_types() {
    let yamcs: &'static str =
        Box::leak(format!("{TYPED},calibrated-rounding:half-up").into());
    assert_eq!(runtime(&document(), yamcs), TRUNC);
    let half: &'static str =
        Box::leak(format!("{TYPED},calibrated-rounding:half-away").into());
    assert_eq!(runtime(&document(), half), HALF_AWAY);
    let even: &'static str =
        Box::leak(format!("{TYPED},calibrated-rounding:half-even").into());
    assert_eq!(runtime(&document(), even), HALF_EVEN);
    let zero: &'static str =
        Box::leak(format!("{TYPED},calibrated-rounding:toward-zero").into());
    assert_eq!(runtime(&document(), zero), TRUNC);
    assert_eq!(runtime(&document(), DOUBLE_READINGS), DOUBLE);
}

#[test]
fn the_generated_python_gives_outputs_of_their_types() {
    for (rounding, want) in [
        ("half-up", TRUNC),
        ("half-away", HALF_AWAY),
        ("half-even", HALF_EVEN),
        ("toward-zero", TRUNC),
    ] {
        let readings = format!("{TYPED},calibrated-rounding:{rounding}");
        if let Some(got) = in_python(&document(), &readings) {
            assert_eq!(got, want, "calibrated-rounding:{rounding}");
        }
    }
    if let Some(got) = in_python(&document(), DOUBLE_READINGS) {
        assert_eq!(got, DOUBLE);
    }
}

#[test]
fn the_generated_c_compiles_as_c_and_cxx() {
    if !support::have_cc() {
        return;
    }
    for readings in [
        format!("{TYPED},calibrated-rounding:half-up"),
        format!("{TYPED},calibrated-rounding:half-away"),
        format!("{TYPED},calibrated-rounding:half-even"),
        format!("{TYPED},calibrated-rounding:toward-zero"),
        DOUBLE_READINGS.to_string(),
    ] {
        let code = generate(&document(), "c", &readings);
        for call in [
            "xtce_pk_output_int(",
            "xtce_pk_output_enum(",
            "xtce_pk_output_bool(",
        ] {
            let typed = readings.starts_with("algorithm-output:typed");
            assert_eq!(code.contains(call), typed, "{readings}: {call}");
        }
        support::assert_compiles(&code, &["c", "c++"]);
    }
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
            let m = e.render(Spelling::CommandLine);
            assert!(m.contains("unsupported"), "{readings}: {m}");
            m
        }
    }
}

#[test]
fn outputs_of_other_than_float_types_are_refused_by_default() {
    let doc = document();
    let why = refused(&doc, "valid-range:runtime-error,boolean-value:boolean");
    for alg in ["MakeSmall", "MakeRanged", "MakeMode", "MakeFlag"] {
        assert!(why.contains(alg), "{alg}: {why}");
    }
    assert!(!why.contains("MakeHalf"), "{why}");
    assert!(why.contains("algorithm-output:reject rejects it"), "{why}");
    assert!(why.contains("(undefined 48)"), "{why}");
    assert!(
        why.contains("its output parameter /Sat/AoMode is of an enumerated"),
        "{why}"
    );
    xtce::assert_default_rejects(&doc, "algorithm-output");
    match xtce::try_compile_with(
        &[&doc],
        &xtce::Options::resolving("algorithm-output:tcsxtce-0"),
    ) {
        Ok(_) => {}
        Err(e) => panic!("algorithm-output:tcsxtce-0: {e}"),
    }
}

#[test]
fn typed_outputs_are_refused_without_a_rounding() {
    let readings = "algorithm-output:typed,valid-range:runtime-error,\
                    boolean-value:boolean,algorithm-output-value:raw,\
                    calibrated-rounding:reject";
    let why = refused(&document(), readings);
    assert!(
        why.contains("calibrated-rounding:reject rejects it"),
        "{why}"
    );
    assert!(why.contains("(undefined 14)"), "{why}");
    for alg in ["MakeSmall", "MakeRanged", "MakeMode"] {
        assert!(why.contains(alg), "{alg}: {why}");
    }
    // A boolean isn't rounded.
    assert!(!why.contains("MakeFlag"), "{why}");
}

#[test]
fn typed_outputs_of_types_no_number_becomes_are_refused() {
    let doc = document().replace(
        r#"<BooleanParameterType name="Flag"/>"#,
        r#"<StringParameterType name="Flag"/>"#,
    );
    let why = refused(&doc, &format!("{TYPED},calibrated-rounding:half-up"));
    assert!(
        why.contains("its output parameter /Sat/AoFlag is of a string type"),
        "{why}"
    );
    assert!(why.contains("algorithm-output:double"), "{why}");
    assert!(!why.contains("MakeSmall"), "{why}");
}

#[test]
fn an_integer_output_wider_than_128_bits_is_refused() {
    let doc = document().replace(
        r#"<IntegerParameterType name="Small" sizeInBits="7" signed="true"/>"#,
        r#"<IntegerParameterType name="Small" sizeInBits="129"/>"#,
    );
    let why = refused(&doc, &format!("{TYPED},calibrated-rounding:half-up"));
    assert!(why.contains("128-bit"), "{why}");
    assert!(why.contains("MakeSmall"), "{why}");
}

/// The mission with AoFlag made (X - 1) / (X - 1): 0 / 0 where X is 1,
/// which fails as Undefined by default and is NaN, which is no number,
/// with `undefined-arithmetic:float-result`; 1 elsewhere.
///
/// # Returns
///
/// The document.
fn nan_document() -> String {
    let flag = "<ParameterInstanceRefOperand parameterRef=\"X\"/>\
                <ValueOperand>1</ValueOperand><Operator>-</Operator>";
    let old = r#"<MathOperation outputParameterRef="AoFlag">"#;
    let doc = document();
    let at = doc.find(old).unwrap() + old.len();
    let end = at + doc[at..].find("<TriggerSet>").unwrap();
    format!(
        "{}{flag}{flag}<Operator>/</Operator>{}",
        &doc[..at],
        &doc[end..]
    )
}

/// The outputs of [`nan_document`], rounding towards zero, for each of
/// [`XS`]: as [`TRUNC`], but AoFlag fails where X is 1.
///
/// # Returns
///
/// Each packet's outputs, as `name=value` joined by commas.
fn nan_trunc() -> Vec<String> {
    TRUNC
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let flag = if i == 0 {
                "error(InvalidValue)"
            } else {
                "true"
            };
            let at = t.find("ao_flag=").unwrap() + "ao_flag=".len();
            let end = at + t[at..].find(',').unwrap();
            format!("{}{flag}{}", &t[..at], &t[end..])
        })
        .collect()
}

#[test]
fn a_nan_boolean_output_fails() {
    let readings = format!(
        "{TYPED},calibrated-rounding:half-up,\
         undefined-arithmetic:float-result"
    );
    let want = nan_trunc();
    assert!(want[0].contains("ao_flag=error(InvalidValue)"), "{want:?}");
    assert_eq!(runtime(&nan_document(), &readings), want);
    if let Some(got) = in_python(&nan_document(), &readings) {
        assert_eq!(got, want);
    }
}

#[test]
fn an_undefined_boolean_output_fails_by_default() {
    let readings = format!("{TYPED},calibrated-rounding:half-up");
    let want: Vec<String> = nan_trunc()
        .iter()
        .map(|t| {
            t.replace("ao_flag=error(InvalidValue)", "ao_flag=error(Undefined)")
        })
        .collect();
    assert!(want[0].contains("ao_flag=error(Undefined)"), "{want:?}");
    assert_eq!(runtime(&nan_document(), &readings), want);
    if let Some(got) = in_python(&nan_document(), &readings) {
        assert_eq!(got, want);
    }
}
