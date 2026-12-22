//! Tests a MathOperationCalibrator whose ParameterInstanceRefOperand
//! names, with `useCalibratedValue="false"`, the raw value of another
//! parameter that a calibrator calibrates. XTCE 1.3's schema says that is
//! how a raw value is named (MathOperationCalibratorType: "If the raw
//! value is needed, specify it explicitly using
//! ParameterInstanceRefOperand"), and the Green Book's 3.4.4 allows it;
//! tcs-xtce once refused the document ("MathOperationCalibrator uses the
//! raw value of calibrated /Sat/X"). Decoding reads the raw value that it
//! keeps beside X's engineering value, in the run-time codec and in the
//! code generated for Rust, C and Python alike.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;
use support::{assert_compiles, have_cc, run_c, run_python};
use tcs_xtce::emit::{c, python, rust};
use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{self, numbered, Datum, Resolutions};
use xtce::{compile_with, mission, Options};

/// The readings the document is read with: a float held as an integer
/// needs one for how it is rounded when it is encoded.
const FLAGS: &str = "calibrated-rounding:half-up";

/// The packet decoded: X's raw value 5, then Y's 9.
const PACKET: [u8; 2] = [5, 9];

/// Gives a mission whose packet P holds X, a float held in an unsigned
/// byte that a polynomial calibrates to twice its raw value, then Y, a
/// float held so that a MathOperationCalibrator calibrates to its own raw
/// value less X's raw value: 9 - 5 = 4 for [`PACKET`], where X's
/// engineering value, 10, would give -1.
///
/// # Returns
///
/// The XTCE document.
fn doc() -> String {
    mission(
        r#"
        <ParameterTypeSet>
          <FloatParameterType name="Twice"><IntegerDataEncoding
              sizeInBits="8"><DefaultCalibrator><PolynomialCalibrator>
              <Term coefficient="2" exponent="1"/></PolynomialCalibrator>
              </DefaultCalibrator></IntegerDataEncoding>
          </FloatParameterType>
          <FloatParameterType name="Less"><IntegerDataEncoding
              sizeInBits="8"><DefaultCalibrator><MathOperationCalibrator>
              <ParameterInstanceRefOperand parameterRef="Y"
                  useCalibratedValue="false"/>
              <ParameterInstanceRefOperand parameterRef="X"
                  useCalibratedValue="false"/>
              <Operator>-</Operator>
              </MathOperationCalibrator></DefaultCalibrator>
              </IntegerDataEncoding></FloatParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="X" parameterTypeRef="Twice"/>
          <Parameter name="Y" parameterTypeRef="Less"/>
        </ParameterSet>
        <ContainerSet><SequenceContainer name="P"><EntryList>
          <ParameterRefEntry parameterRef="X"/>
          <ParameterRefEntry parameterRef="Y"/>
        </EntryList></SequenceContainer></ContainerSet>"#,
        "",
    )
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
fn encoding_y_is_refused_as_its_calibrator_has_no_inverse() {
    // No MathOperationCalibrator is inverted for encoding, this one no
    // more than any other: Y's engineering value can't be packed, though
    // its raw value can.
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
        "Y: ",
        "cannot be inverted for encoding",
        "never a MathOperationCalibrator",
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
                  p = sat.P.decode(bytes([5, 9]))\n\
                  print(p.x, p.y)\n";
    if let Some(out) = run_python(&code, script) {
        assert_eq!(out.trim(), "10.0 4.0");
    }
}

#[test]
fn the_generated_c_reads_the_raw_value() {
    let m = compile_with(&[&doc()], &Options::current(FLAGS));
    let code = c::emit(&m, "test.xtce", Some("sat_")).unwrap();
    let main = r#"int main(void) {
	static const uint8_t packet[2] = {5, 9};
	sat_P p;
	if (sat_P_decode(&p, packet, sizeof packet, NULL) != 0)
		return 1;
	printf("%g %g\n", p.x, p.y);
	return 0;
}
"#;
    if let Some(got) = run_c(&code, main) {
        assert_eq!(got, "10 4\n");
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
}
