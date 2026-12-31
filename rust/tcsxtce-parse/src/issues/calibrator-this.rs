// A MathOperationCalibrator's ThisParameterOperand (ambiguous 5):
// refused; the raw value, the calibrator's input, as tcs-xtce 0 read
// it; or the calibrated value, which in a calibrator is refused as a
// loop, as the calibrator computes it, and which an XTCE 1.2
// ParameterToSet's Derivation keeps as XTCE 1.3 reads it, the
// target's calibrated value (1213-105; the user, 2026-12-28).
was(
    "calibrator-this",
    &["reject", "raw", "calibrated"],
    &["raw"],
)
