// An input of a checksum's, transform's, inversion's or stream's
// algorithm, or a MathOperationCalibrator's operand, decoded after the
// algorithm or calibrator runs (undefined 85): refused; or, for a
// MathOperationCalibrator's operand, the operand's "last received/
// assigned value" as the schema words it, the value a packet before
// gave it (previous-value, not built yet).
issue("hook-input-order", &["reject", "previous-value"])
