//! Checks that the run-time codec computes the elementary functions with
//! the library `--resolve-open calibration-precision` chooses: libm by
//! default, and CORE-MATH, correctly rounded, with `correctly-rounded`,
//! which only a build with the coremath-c feature can read.

use tcsxtce::packet::{self as pk, MathOperator};
use tcsxtce_parse::dynxtce::numbered;
use tcsxtce_parse::dynxtce::{Datum, Mission, Resolutions};
use tcsxtce_parse::setting::Spelling;

/// A mission whose one parameter, X, is an 8-bit raw value calibrated by
/// asinh.
const DOC: &str = r#"<SpaceSystem
    xmlns="http://www.omg.org/spec/XTCE/20250214" name="Sat">
  <TelemetryMetaData>
    <ParameterTypeSet>
      <FloatParameterType name="XT" sizeInBits="64">
        <IntegerDataEncoding sizeInBits="8"><DefaultCalibrator>
          <MathOperationCalibrator><ThisParameterOperand/>
            <Operator>asinh</Operator></MathOperationCalibrator>
        </DefaultCalibrator></IntegerDataEncoding>
      </FloatParameterType>
    </ParameterTypeSet>
    <ParameterSet><Parameter name="X" parameterTypeRef="XT"/></ParameterSet>
    <ContainerSet><SequenceContainer name="P"><EntryList>
      <ParameterRefEntry parameterRef="X"/>
    </EntryList></SequenceContainer></ContainerSet>
  </TelemetryMetaData>
</SpaceSystem>"#;

/// Reads the mission with resolutions, its ThisParameterOperand read as
/// the raw value (`calibrator-this:raw`) and its calibrated value rounded
/// half up (`calibrated-rounding:half-up`).
///
/// # Arguments
///
/// * `flags` - A `--resolve-open` value.
///
/// # Returns
///
/// The mission.
///
/// # Errors
///
/// Why it could not be read.
fn read(flags: &str) -> Result<Mission, String> {
    // X's calibrated value is rounded half up, as tcs-xtce 0 rounded it
    // (undefined 14).
    // An empty value is refused: "" here stands for none.
    let given = [flags, "calibrator-this:raw,calibrated-rounding:half-up"];
    let r = Resolutions::parse(given.into_iter().filter(|v| !v.is_empty()))
        .unwrap();
    Mission::read_from_with(numbered([DOC.as_bytes()]), &r)
        .map_err(|e| e.render(Spelling::CommandLine))
}

/// Decodes X from each raw value.
///
/// # Arguments
///
/// * `m` - The mission.
///
/// # Returns
///
/// X's engineering value for each raw value 0 to 255.
fn decoded(m: &Mission) -> Vec<f64> {
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let x = m.parameter(m.top(), "/Sat/X").unwrap();
    (0..=255u8)
        .map(|raw| {
            let mut scratch = m.scratch();
            m.unpack(p, &[raw], &mut scratch).unwrap();
            let mut store = m.store();
            store.commit(&scratch).unwrap();
            match store.get(x).unwrap() {
                Datum::Float(v) => v,
                d => panic!("{d:?}"),
            }
        })
        .collect()
}

#[test]
fn by_default_an_elementary_function_is_rejected() {
    let why = read("").unwrap_err();
    assert!(
        why.contains("calibration-precision:reject rejects it"),
        "{why}"
    );
    let old = decoded(&read("calibration-precision:tcsxtce-0").unwrap());
    assert_eq!(old, decoded(&read("all:tcsxtce-0").unwrap()));
    assert_eq!(old, decoded(&read("calibration-precision:libm").unwrap()));
}

#[test]
fn with_libm_the_functions_are_libms() {
    let got = decoded(&read("calibration-precision:libm").unwrap());
    for (raw, v) in got.iter().enumerate() {
        let want = pk::math(MathOperator::Asinh, raw as f64, 0.0);
        assert_eq!(v.to_bits(), want.to_bits(), "{raw}");
    }
}

#[cfg(feature = "coremath-c")]
#[test]
fn correctly_rounded_functions_are_core_maths() {
    let got =
        decoded(&read("calibration-precision:correctly-rounded").unwrap());
    let mut differ = 0;
    for (raw, v) in got.iter().enumerate() {
        let x = raw as f64;
        let want = pk::correctly_rounded(MathOperator::Asinh, x, 0.0);
        assert_eq!(v.to_bits(), want.to_bits(), "{raw}");
        if want.to_bits() != pk::math(MathOperator::Asinh, x, 0.0).to_bits() {
            differ += 1;
        }
    }
    // Some raw value tells the libraries apart, so the test shows which
    // one was called.
    assert!(differ > 0);
}

#[cfg(not(feature = "coremath-c"))]
#[test]
fn correctly_rounded_needs_the_feature() {
    let Err(why) = read("calibration-precision:correctly-rounded") else {
        panic!("read without CORE-MATH");
    };
    assert!(why.contains("coremath-c"), "{why}");
}
