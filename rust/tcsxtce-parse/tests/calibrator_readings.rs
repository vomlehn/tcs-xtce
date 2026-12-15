//! Checks the readings of points XTCE leaves open about calibrators that
//! `--resolve-open` chooses: a MathOperationCalibrator's
//! ThisParameterOperand (`calibrator-this`) and a spline's order
//! (`spline-order`): each default refusal, and each other reading's effect
//! on the run-time codec.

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

/// A SplineCalibrator through (0, 0), (2, 4) and (4, 16).
///
/// # Arguments
///
/// * `order`  - The spline's order.
/// * `orders` - Each point's own order attribute, or "" for none.
///
/// # Returns
///
/// The calibrator.
fn spline(order: u32, orders: [&str; 3]) -> String {
    let points: String = [(0, 0), (2, 4), (4, 16)]
        .iter()
        .zip(orders)
        .map(|((r, c), o)| {
            let o = if o.is_empty() {
                String::new()
            } else {
                format!(r#" order="{o}""#)
            };
            format!(r#"<SplinePoint raw="{r}" calibrated="{c}"{o}/>"#)
        })
        .collect();
    format!(r#"<SplineCalibrator order="{order}">{points}"#)
        + "</SplineCalibrator>"
}

#[test]
fn a_spline_of_order_above_1_follows_spline_order() {
    // Ambiguous 6: a quadratic "fit" or "spline", which readings draw
    // differently between the points.
    let text = calibrated(&spline(2, ["", "", ""]));
    let linear = calibrated(&spline(1, ["", "", ""]));
    assert_rejects(&text, &linear, "spline-order:reject");
    let got = resolved(&text, "spline-order:reject").unwrap_err();
    assert!(got.contains("of order 2"), "{got}");
    assert!(got.contains("(ambiguous 6)"), "{got}");
    // local: the polynomial through the segment's first point and those
    // after it, here the three points, x squared.
    let m = runtime(&text, "spline-order:local");
    assert_eq!(decoded(&m, &[1]), Ok("Float(1.0)".into()));
    assert_eq!(decoded(&m, &[3]), Ok("Float(9.0)".into()));
}

#[test]
fn points_whose_orders_differ_follow_spline_order() {
    // Ambiguous 6: nothing says which segments a point's order covers, so
    // even the last point's, which local doesn't use, makes a difference.
    let steps = calibrated(&spline(1, ["0", "", ""]));
    let same = calibrated(&spline(0, ["0", "0", "0"]));
    assert_rejects(&steps, &same, "spline-order:reject");
    let last = calibrated(&spline(1, ["", "", "0"]));
    let got = resolved(&last, "spline-order:reject").unwrap_err();
    assert!(got.contains("points' orders differ"), "{got}");
    // local: a point's order covers the segment that starts at it.
    let m = runtime(&steps, "spline-order:local");
    assert_eq!(decoded(&m, &[1]), Ok("Float(0.0)".into()));
    assert_eq!(decoded(&m, &[3]), Ok("Float(10.0)".into()));
    let m = runtime(&last, "spline-order:local");
    assert_eq!(decoded(&m, &[3]), Ok("Float(10.0)".into()));
}
