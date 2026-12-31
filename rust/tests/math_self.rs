//! Tests of the code generated for a MathOperationCalibrator whose
//! ParameterInstanceRefOperand names the raw value of the parameter it
//! calibrates, with `useCalibratedValue="false"`: the schema's
//! MathOperationCalibratorType says that is how the raw value is named,
//! so it is the value being calibrated, as a ThisParameterOperand read as
//! the raw value (`calibrator-this:raw`) is.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;
use support::{assert_compiles, have_cc};
use tcs_xtce::emit::{c, python, rust};
use xtce::{compile_with, mission, Options};

/// The readings both documents are read with: a float held as an
/// integer needs one for rounding, and a ThisParameterOperand one for
/// what it names.
const FLAGS: &str = "calibrated-rounding:half-up,calibrator-this:raw";

/// Gives a mission whose packet P holds X, then Y, an 8-bit integer that
/// a MathOperationCalibrator calibrates to 4 `raw` * 1 +.
///
/// # Arguments
///
/// * `raw` - The operand naming Y's raw value.
///
/// # Returns
///
/// The XTCE document.
fn doc(raw: &str) -> String {
    mission(
        &format!(
            r#"
        <ParameterTypeSet>
          <IntegerParameterType name="U8" signed="false">
            <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
          <FloatParameterType name="F" sizeInBits="64">
            <IntegerDataEncoding sizeInBits="8">
            <DefaultCalibrator><MathOperationCalibrator>{raw}
            <ValueOperand>4</ValueOperand><Operator>*</Operator>
            <ValueOperand>1</ValueOperand><Operator>+</Operator>
            </MathOperationCalibrator></DefaultCalibrator>
            </IntegerDataEncoding></FloatParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="X" parameterTypeRef="U8"/>
          <Parameter name="Y" parameterTypeRef="F"/>
        </ParameterSet>
        <ContainerSet><SequenceContainer name="P"><EntryList>
          <ParameterRefEntry parameterRef="X"/>
          <ParameterRefEntry parameterRef="Y"/>
        </EntryList></SequenceContainer></ContainerSet>"#
        ),
        "",
    )
}

/// Generates the Python, Rust and C for a document.
///
/// # Arguments
///
/// * `text` - The document.
///
/// # Returns
///
/// The code, by language.
fn emitted(text: &str) -> [(&'static str, String); 3] {
    let m = compile_with(&[text], &Options::current(FLAGS));
    [
        ("python", python::emit(&m, "test.xtce").unwrap()),
        ("rust", rust::emit(&m, "test.xtce", true)),
        ("c", c::emit(&m, "test.xtce", None).unwrap()),
    ]
}

#[test]
fn its_code_is_a_this_parameter_operands() {
    // Before, the document was refused as a criterion or IncludeCondition
    // referring forward.
    let own = emitted(&doc(r#"<ParameterInstanceRefOperand parameterRef="Y"
            useCalibratedValue="false"/>"#));
    let this = emitted(&doc("<ThisParameterOperand/>"));
    for ((lang, got), (_, want)) in own.iter().zip(this.iter()) {
        assert_eq!(got, want, "{lang}");
    }
    if have_cc() {
        assert_compiles(&own[2].1, &["c", "c++"]);
    }
    // Y's raw 3 is calibrated to 13.
    let script = "import sat\n\
                  print(sat.P.decode(bytes([9, 3])).y)\n";
    if let Some(out) = support::run_python(&own[0].1, script) {
        assert_eq!(out.trim(), "13.0");
    }
}
