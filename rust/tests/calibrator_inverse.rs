//! Tests of `--resolve-open calibrator-inverse` (undefined 158): whether
//! packing a telemetry value from its engineering value takes it back
//! through the calibrator its type has. Under `reject`, the default,
//! packing such a value fails with NotInvertible, where a calibrator the
//! document gives would be inverted, and only there; under `invert` it
//! is inverted, as tcs-xtce did before the option, which the tcs-xtce 0
//! pin gives too. Each reading is checked in the run-time codec and in
//! the code generated for Python, C and Rust.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;
use support::{run_c, run_python};

use tcs_xtce::emit::{c, python, rust};
use tcsxtce_parse::dynxtce::{self, numbered, Datum, Resolutions};
use tcsxtce_parse::model::Mission;
use xtce::{compile_with, mission, Options, TCSXTCE_0};

/// A mission with one telemetry container, P, of three parameters, each
/// one byte: F, a flag; S, calibrated by 2x + 1; and Q, calibrated by 2x
/// where F is 1 and not calibrated otherwise, as its
/// ContextCalibratorList has no DefaultCalibrator.
///
/// # Returns
///
/// The document's text.
fn doc() -> String {
    mission(
        r#"<ParameterTypeSet>
        <IntegerParameterType name="U8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
        <FloatParameterType name="Lin">
          <IntegerDataEncoding sizeInBits="8"><DefaultCalibrator>
          <PolynomialCalibrator><Term coefficient="1" exponent="0"/>
          <Term coefficient="2" exponent="1"/></PolynomialCalibrator>
          </DefaultCalibrator></IntegerDataEncoding></FloatParameterType>
        <FloatParameterType name="Ctx">
          <IntegerDataEncoding sizeInBits="8"><ContextCalibratorList>
          <ContextCalibrator><ContextMatch>
          <Comparison parameterRef="F" value="1"/></ContextMatch>
          <Calibrator><PolynomialCalibrator>
          <Term coefficient="2" exponent="1"/></PolynomialCalibrator>
          </Calibrator></ContextCalibrator></ContextCalibratorList>
          </IntegerDataEncoding></FloatParameterType>
        </ParameterTypeSet><ParameterSet>
        <Parameter name="F" parameterTypeRef="U8"/>
        <Parameter name="S" parameterTypeRef="Lin"/>
        <Parameter name="Q" parameterTypeRef="Ctx"/>
        </ParameterSet><ContainerSet><SequenceContainer name="P">
        <EntryList><ParameterRefEntry parameterRef="F"/>
        <ParameterRefEntry parameterRef="S"/>
        <ParameterRefEntry parameterRef="Q"/></EntryList>
        </SequenceContainer></ContainerSet>"#,
        "",
    )
}

/// Compiles the mission under tcs-xtce 0's readings and the given ones.
///
/// # Arguments
///
/// * `flags` - A `--resolve-open` value, or "" for none.
///
/// # Returns
///
/// The mission.
fn generated(flags: &'static str) -> Mission {
    let opts = Options {
        resolve: vec![flags],
        ..Options::default()
    };
    compile_with(&[&doc()], &opts)
}

/// Reads the mission into the run-time codec under tcs-xtce 0's
/// readings and the given ones.
///
/// # Arguments
///
/// * `flags` - A `--resolve-open` value, or "" for none.
///
/// # Returns
///
/// The mission.
fn runtime(flags: &'static str) -> dynxtce::Mission {
    let given = [TCSXTCE_0, flags].into_iter().filter(|f| !f.is_empty());
    let r = Resolutions::parse(given).unwrap();
    dynxtce::Mission::read_from_with(numbered([doc().as_bytes()]), &r).unwrap()
}

/// Packs P with the run-time codec: F, S and Q as given, S and Q as
/// engineering values, or as raw values, whole numbers, where `raw`
/// holds.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `f`   - F's value.
/// * `s`   - S's value.
/// * `q`   - Q's value.
/// * `raw` - Whether S and Q are set as raw values.
///
/// # Returns
///
/// The packet as hex, or what packing says when it fails.
fn packed(m: &dynxtce::Mission, f: i64, s: f64, q: f64, raw: bool) -> String {
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let slot = |name: &str| m.parameter(m.top(), name).unwrap();
    let mut store = m.store();
    store.set(slot("/Sat/F"), Datum::Int(f.into())).unwrap();
    for (name, v) in [("/Sat/S", s), ("/Sat/Q", q)] {
        if raw {
            store.set_raw(slot(name), Datum::Int(v as i128)).unwrap();
        } else {
            store.set(slot(name), Datum::Float(v)).unwrap();
        }
    }
    let mut out = tcsxtce_parse::buffer::Buffer::with_capacity(8);
    match m.pack(p, &store, &mut out) {
        Ok(b) => b.iter().map(|x| format!("{x:02x}")).collect(),
        Err(e) => m.describe(&e),
    }
}

#[test]
fn reject_refuses_an_inversion_in_the_runtime_codec() {
    // S's calibrator would be inverted, and Q's where F is 1. reject is
    // the default, which resolve.rs's own tests check; these start from
    // the tcs-xtce 0 pin, which inverts, so they name it.
    let m = runtime("calibrator-inverse:reject");
    for f in [0, 1] {
        let e = packed(&m, f, 7.0, 6.0, false);
        assert!(e.contains("can't be packed"), "{f}: {e}");
        assert!(e.contains("undefined 158"), "{f}: {e}");
        assert!(e.contains("calibrator-inverse:invert"), "{f}: {e}");
    }
}

#[test]
fn reject_refuses_only_where_an_inversion_is_needed() {
    let m = runtime("calibrator-inverse:reject");
    // Raw values are packed as they are.
    assert_eq!(packed(&m, 1, 3.0, 3.0, true), "010303");
    // S set raw, Q set as an engineering value where F isn't 1, which
    // picks no calibrator: nothing is inverted.
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let slot = |name: &str| m.parameter(m.top(), name).unwrap();
    let mut store = m.store();
    store.set(slot("/Sat/F"), Datum::Int(0.into())).unwrap();
    store.set_raw(slot("/Sat/S"), Datum::Int(3)).unwrap();
    store.set(slot("/Sat/Q"), Datum::Float(6.0)).unwrap();
    let mut out = tcsxtce_parse::buffer::Buffer::with_capacity(8);
    let got = m.pack(p, &store, &mut out).map(|b| b.to_vec());
    assert_eq!(got.unwrap(), [0, 3, 6]);
    // Where F is 1, Q's calibrator is picked, and refused.
    store.set(slot("/Sat/F"), Datum::Int(1.into())).unwrap();
    let e = m.describe(&m.pack(p, &store, &mut out).unwrap_err());
    assert!(e.contains("calibrator-inverse:invert"), "{e}");
}

#[test]
fn invert_inverts_in_the_runtime_codec() {
    let m = runtime("calibrator-inverse:invert");
    // S: 7 = 2 * 3 + 1. Q: 6 = 2 * 3 where F is 1, and 6 itself where
    // it isn't.
    assert_eq!(packed(&m, 1, 7.0, 6.0, false), "010303");
    assert_eq!(packed(&m, 0, 7.0, 6.0, false), "000306");
}

/// The Python run on the generated module: P packed with F 0 and 1, S
/// 7 and Q 6, each line its hex or the kind of error it raises.
const SCRIPT: &str = r#"import sat
pk = sat.pk
for f in (0, 1):
    try:
        print(sat.P(f=f, s=7.0, q=6.0).to_bytes().hex())
    except pk.PacketError as e:
        print("error " + e.kind)
"#;

/// The C run on the generated code: P encoded with F 0 and 1, S 7 and
/// Q 6, each line its hex or the error code.
const MAIN: &str = r#"int main(void)
{
	for (int f = 0; f < 2; ++f) {
		uint8_t out[sat_P_MAX_BYTES];
		size_t len = 0;
		xtce_pk_error err;
		sat_P p;
		sat_P_init(&p);
		p.f = f;
		p.s = 7.0;
		p.q = 6.0;
		int rc = sat_P_encode(&p, out, sizeof out, &len, &err);
		if (rc != 0) {
			printf("error %d\n", rc == XTCE_PK_NOT_INVERTIBLE);
			continue;
		}
		for (size_t i = 0; i < len; ++i)
			printf("%02x", out[i]);
		printf("\n");
	}
	return 0;
}
"#;

#[test]
fn reject_refuses_an_inversion_in_generated_code() {
    let m = generated("calibrator-inverse:reject");
    let py = python::emit(&m, "test.xtce").unwrap();
    if let Some(got) = run_python(&py, SCRIPT) {
        // S is refused whatever F is.
        assert_eq!(got, "error NotInvertible\nerror NotInvertible\n");
    }
    let cs = c::emit(&m, "test.xtce", None).unwrap();
    if let Some(got) = run_c(&cs, MAIN) {
        assert_eq!(got, "error 1\nerror 1\n");
    }
    let rs = rust::emit(&m, "test.xtce", true);
    assert!(rs.contains("PacketError::NotInvertible"), "{rs}");
    assert!(!rs.contains("polynomial_inverse"), "{rs}");
}

#[test]
fn reject_leaves_an_uncalibrated_context_in_generated_code() {
    // With S's calibrator gone, only Q's is left: refused where F is 1,
    // which picks it, and Q packed as it is where F is 0.
    let text =
        doc().replace(r#"parameterTypeRef="Lin""#, r#"parameterTypeRef="U8""#);
    let opts = Options {
        resolve: vec!["calibrator-inverse:reject"],
        ..Options::default()
    };
    let m = compile_with(&[&text], &opts);
    let py = python::emit(&m, "test.xtce").unwrap();
    if let Some(got) = run_python(&py, &SCRIPT.replace("7.0", "7")) {
        assert_eq!(got, "000706\nerror NotInvertible\n");
    }
    let cs = c::emit(&m, "test.xtce", None).unwrap();
    if let Some(got) = run_c(&cs, MAIN) {
        assert_eq!(got, "000706\nerror 1\n");
    }
}

#[test]
fn invert_inverts_in_generated_code() {
    let m = generated("calibrator-inverse:invert");
    let py = python::emit(&m, "test.xtce").unwrap();
    if let Some(got) = run_python(&py, SCRIPT) {
        assert_eq!(got, "000306\n010303\n");
    }
    let cs = c::emit(&m, "test.xtce", None).unwrap();
    if let Some(got) = run_c(&cs, MAIN) {
        assert_eq!(got, "000306\n010303\n");
    }
    let rs = rust::emit(&m, "test.xtce", true);
    assert!(rs.contains("polynomial_inverse"), "{rs}");
}

#[test]
fn the_tcsxtce_0_pin_inverts() {
    // tcs-xtce 0 inverted the calibrator, so all:tcsxtce-0, which these
    // helpers start from, and calibrator-inverse:tcsxtce-0 give invert.
    for flags in ["", "calibrator-inverse:tcsxtce-0"] {
        let m = runtime(flags);
        assert_eq!(packed(&m, 1, 7.0, 6.0, false), "010303", "{flags}");
        assert_eq!(packed(&m, 0, 7.0, 6.0, false), "000306", "{flags}");
        let py = python::emit(&generated(flags), "test.xtce").unwrap();
        if let Some(got) = run_python(&py, SCRIPT) {
            assert_eq!(got, "000306\n010303\n", "{flags}");
        }
    }
}
