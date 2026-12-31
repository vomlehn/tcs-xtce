//! Tests a MathOperationCalibrator whose ParameterInstanceRefOperand
//! names, with `useCalibratedValue="false"`, the raw value of another
//! parameter that a calibrator calibrates. XTCE 1.3's schema says that is
//! how a raw value is named (MathOperationCalibratorType: "If the raw
//! value is needed, specify it explicitly using
//! ParameterInstanceRefOperand"), and the Green Book's 3.4.4 allows it;
//! tcs-xtce once refused the document ("MathOperationCalibrator uses the
//! raw value of calibrated /Sat/X"). Decoding reads the raw value that it
//! keeps beside X's engineering value, in the run-time codec and in the
//! code generated for Rust, C and Python alike. A MathAlgorithm's input
//! names one the same way, as the manual says its inputs are taken as a
//! MathOperationCalibrator's operands are; tcs-xtce once refused that too
//! ("the raw value of calibrated /Sat/X"), and the generated code once
//! named the raw value in `algorithms()` without binding it. The mission
//! is `tests/mission/math-raw-operand.xtce`; the Makefile generates its
//! Rust, and the C and Python are generated here.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

/// The mission's Rust, generated with [`FLAGS`].
#[path = "mission/math_raw_operand.rs"]
mod mro;

use support::{assert_compiles, have_cc, run_c, run_python, top};
use tcs_xtce::emit::{c, python, rust};
use tcsxtce::packet::Packet;
use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{self, numbered, Algorithm, Datum, Resolutions};
use xtce::{compile_with, Options};

/// The readings the document is read with: a float held as an integer
/// needs one for how it is rounded when it is encoded, packing X from its
/// engineering value needs its calibrator inverted (undefined 158), and
/// its float types, which leave sizeInBits to its default of 32, need
/// their calibrators to decide (ambiguous 25).
const FLAGS: &str = "calibrated-rounding:half-up,calibrator-inverse:invert,\
                     float-type-size:encoding-size";

/// The packet decoded: X's raw value 5, then Y's 9.
const PACKET: [u8; 2] = [5, 9];

/// Reads `tests/mission/math-raw-operand.xtce`, whose packet P holds X,
/// a float held in an unsigned byte that a polynomial calibrates to twice
/// its raw value, then Y, a float held so that a MathOperationCalibrator
/// calibrates to its own raw value less X's raw value: 9 - 5 = 4 for
/// [`PACKET`], where X's engineering value, 10, would give -1. Each packet
/// runs the algorithm Sum, whose output, Total, is X's raw value plus Y:
/// 5 + 4 = 9 for [`PACKET`], where X's engineering value would give 14,
/// and the custom algorithm Kept, whose output, Copy, the application's
/// function gives from X's raw value.
///
/// # Returns
///
/// The XTCE document.
fn doc() -> String {
    let path = top().join("tests/mission/math-raw-operand.xtce");
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// Reads the document into the run-time codec.
///
/// # Returns
///
/// The mission.
fn runtime() -> dynxtce::Mission {
    let r = Resolutions::parse([FLAGS]).unwrap();
    let text = doc();
    dynxtce::Mission::read_from_with(numbered([text.as_bytes()]), &r)
        .unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn the_run_time_codec_reads_the_raw_value() {
    let m = runtime();
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut scratch = m.scratch();
    m.unpack(p, &PACKET, &mut scratch)
        .unwrap_or_else(|e| panic!("{}", m.describe(&e)));
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    let value = |name: &str| {
        let slot = m.parameter(m.top(), name).unwrap();
        format!("{:?}", store.get(slot).unwrap())
    };
    assert_eq!(value("/Sat/X"), format!("{:?}", Datum::Float(10.0)));
    assert_eq!(value("/Sat/Y"), format!("{:?}", Datum::Float(4.0)));
}

#[test]
fn the_run_time_codec_gives_an_algorithm_the_raw_value() {
    let mut m = runtime();
    m.set_algorithm(
        "Kept",
        Algorithm::outputs(|i, out| match i.named("x") {
            Some(Datum::Int(x)) => {
                out[0] = x as f64 + 100.0;
                true
            }
            d => panic!("{d:?} is not X's raw value"),
        }),
    )
    .unwrap();
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut scratch = m.scratch();
    m.unpack(p, &PACKET, &mut scratch)
        .unwrap_or_else(|e| panic!("{}", m.describe(&e)));
    let mut got = Vec::new();
    m.derived(&scratch, |n, d| got.push(format!("{n}={d}")))
        .unwrap();
    assert_eq!(got, ["Total=9.0", "Copy=105.0"]);
}

#[test]
fn encoding_y_is_refused_as_its_calibrator_has_no_inverse() {
    // No MathOperationCalibrator is inverted for encoding, this one no
    // more than any other, as XTCE doesn't say how (undefined 151): Y's
    // engineering value can't be packed, though its raw value can. The
    // refusal names the resolution that makes it.
    let m = runtime();
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let slot = |name: &str| m.parameter(m.top(), name).unwrap();
    let mut store = m.store();
    store.set(slot("/Sat/X"), Datum::Float(10.0)).unwrap();
    store.set(slot("/Sat/Y"), Datum::Float(4.0)).unwrap();
    let mut out = Buffer::with_capacity(4);
    let e = m.pack(p, &store, &mut out).unwrap_err();
    let said = m.describe(&e);
    for says in [
        "the engineering value of Y can't be packed",
        "never a MathOperationCalibrator",
        "(undefined 151",
        "math-calibrator-inverse:reject",
        "set its raw value instead",
    ] {
        assert!(said.contains(says), "{says}: {said}");
    }
    store.set_raw(slot("/Sat/Y"), Datum::Int(9)).unwrap();
    let mut out = Buffer::with_capacity(4);
    assert_eq!(m.pack(p, &store, &mut out).unwrap(), &PACKET);
}

#[test]
fn the_generated_python_reads_the_raw_value() {
    let m = compile_with(&[&doc()], &Options::current(FLAGS));
    let code = python::emit(&m, "test.xtce").unwrap();
    let script = "import sat\n\
                  sat.HOOKS['kept'] = lambda x: [x + 100.0]\n\
                  p = sat.P.decode(bytes([5, 9]))\n\
                  print(p.x, p.y, p.algorithms())\n";
    if let Some(out) = run_python(&code, script) {
        assert_eq!(out.trim(), "10.0 4.0 [('total', 9.0), ('copy', 105.0)]");
    }
}

#[test]
fn the_generated_python_refuses_to_invert_the_calibrator() {
    // As the run-time codec does (undefined 151), naming the resolution
    // in the Python bridge's terms.
    let m = compile_with(&[&doc()], &Options::current(FLAGS));
    let code = python::emit(&m, "test.xtce").unwrap();
    let script = "import sat\n\
                  from tcsxtce.packet import PacketError\n\
                  p = sat.P.decode(bytes([5, 9]))\n\
                  try:\n    \
                      p.to_bytes()\n    \
                      print('packed')\n\
                  except PacketError as e:\n    \
                      print(e.kind, str(e))\n";
    if let Some(out) = run_python(&code, script) {
        for says in [
            "NotInvertible ",
            "(undefined 151",
            "math-calibrator-inverse:reject",
        ] {
            assert!(out.contains(says), "{says}: {out}");
        }
    }
}

#[test]
fn the_generated_c_reads_the_raw_value() {
    let m = compile_with(&[&doc()], &Options::current(FLAGS));
    let code = c::emit(&m, "test.xtce", Some("sat_")).unwrap();
    let main = r#"
static bool kept(const sat_kept_inputs *in, double *out)
{
	out[0] = in->x + 100.0;
	return true;
}

int main(void) {
	static const uint8_t packet[2] = {5, 9};
	sat_P p;
	xtce_pk_output o[2];
	size_t n = 0;
	int i;
	sat_hook_kept = kept;
	if (sat_P_decode(&p, packet, sizeof packet, NULL) != 0)
		return 1;
	printf("%g %g", p.x, p.y);
	if (sat_P_algorithms(&p, o, &n, NULL) != 0 || n != 2)
		return 1;
	for (i = 0; i < 2; i++)
		printf(" %s=%g", o[i].present ? o[i].name : "-", o[i].value);
	printf("\n");
	return 0;
}
"#;
    if let Some(got) = run_c(&code, main) {
        assert_eq!(got, "10 4 total=9 copy=105\n");
    }
    if have_cc() {
        assert_compiles(&code, &["c", "c++"]);
    }
}

#[test]
fn the_generated_rust_reads_the_raw_value() {
    // Y's calibration reads raw<id>, X's raw value, which decoding keeps,
    // not X's field.
    let m = compile_with(&[&doc()], &Options::current(FLAGS));
    let code = rust::emit(&m, "test.xtce", true);
    let kept = code
        .lines()
        .find(|l| l.contains("let mut raw") && l.contains(": u8"))
        .unwrap_or_else(|| panic!("no kept raw value:\n{code}"));
    let var = kept
        .split_whitespace()
        .nth(2)
        .unwrap()
        .trim_end_matches(':');
    assert!(code.contains(&format!("{var}) as f64)")), "{var}:\n{code}");
    // Sum's output reads it from the record's raw values, absent for a
    // packet built rather than decoded.
    let bound = format!("let {var} = self.raw_values.as_ref().map_or(");
    assert!(code.contains(&bound), "{bound}:\n{code}");
    assert!(code.contains("self.raw_values.is_none()"), "{code}");
}

/// Kept's function, as the module's hook takes it: Copy is X's raw value
/// plus 100, so that X's engineering value would give 110.
///
/// # Arguments
///
/// * `i`   - Its input, X's raw value.
/// * `out` - Gets Copy.
///
/// # Returns
///
/// True: it always succeeds.
fn kept(i: &mro::hooks::KeptInputs, out: &mut [f64]) -> bool {
    out[0] = f64::from(i.x) + 100.0;
    true
}

#[test]
fn the_generated_rust_gives_an_algorithm_the_raw_value() {
    // Sum and Kept read X's raw value from the record's raw values.
    let _ = mro::hooks::KEPT.set(kept);
    let p = mro::P::decode(&PACKET).unwrap();
    assert_eq!((p.x, p.y), (10.0, 4.0));
    let got: Vec<String> = p
        .algorithms()
        .unwrap()
        .as_slice()
        .iter()
        .map(|o| format!("{}={:?}", o.name, o.value))
        .collect();
    assert_eq!(got, ["total=Float(9.0)", "copy=Float(105.0)"]);
}

#[test]
fn the_generated_rust_gives_no_output_without_raw_values() {
    // A packet the program builds, not decoded, keeps no raw values, and
    // an algorithm reading one has no output.
    let _ = mro::hooks::KEPT.set(kept);
    let mut p = mro::P::decode(&PACKET).unwrap();
    p.raw_values = None;
    let got: Vec<String> = p
        .algorithms()
        .unwrap()
        .as_slice()
        .iter()
        .map(|o| format!("{}={:?}", o.name, o.value))
        .collect();
    assert_eq!(got, ["total=Absent", "copy=Absent"]);
}
