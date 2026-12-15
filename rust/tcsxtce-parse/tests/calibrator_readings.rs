//! Checks the readings of points XTCE leaves open about calibrators that
//! `--resolve-open` chooses: a MathOperationCalibrator's
//! ThisParameterOperand (`calibrator-this`): each default refusal, and
//! each other reading's effect on the run-time codec.

mod xtce;

use xtce::{assert_rejects, decoded, resolved, runtime, typed};

/// A mission whose parameter X is a float held as an 8-bit unsigned
/// integer, with a calibrator.
///
/// # Arguments
///
/// * `cal` - The DefaultCalibrator's content.
///
/// # Returns
///
/// The document.
fn calibrated(cal: &str) -> String {
    typed(
        &format!(
            r#"<FloatParameterType name="F" sizeInBits="64">
                 <IntegerDataEncoding sizeInBits="8"><DefaultCalibrator>
                   {cal}
                 </DefaultCalibrator></IntegerDataEncoding>
               </FloatParameterType>"#
        ),
        "F",
    )
}

/// A MathOperationCalibrator that multiplies an operand by 2.
///
/// # Arguments
///
/// * `operand` - The operand, as XML.
///
/// # Returns
///
/// The calibrator.
fn doubling(operand: &str) -> String {
    format!(
        "<MathOperationCalibrator>{operand}<ValueOperand>2</ValueOperand>\
         <Operator>*</Operator></MathOperationCalibrator>"
    )
}

#[test]
fn this_in_a_calibrator_follows_calibrator_this() {
    // Ambiguous 5: "the calibrator's value only", which can't be the
    // calibrated value, as the calibrator computes it.
    let text = calibrated(&doubling("<ThisParameterOperand/>"));
    let fine = calibrated(&doubling("<ValueOperand>3</ValueOperand>"));
    assert_rejects(&text, &fine, "calibrator-this:reject");
    let got = resolved(&text, "calibrator-this:reject").unwrap_err();
    assert!(got.contains("(ambiguous 5)"), "{got}");
    assert!(got.contains("its other resolution, raw"), "{got}");
    // raw: the operand is the value the calibrator calibrates.
    let m = runtime(&text, "calibrator-this:raw");
    assert_eq!(decoded(&m, &[21]), Ok("Float(42.0)".into()));
}
