// A MathOperationCalibrator's ParameterInstanceRefOperand naming the
// calibrated value of the parameter it calibrates, or its
// ThisParameterOperand, which the schema calls "the calibrator's value
// only" (ambiguous 5 and 23): refused, or refused as a loop, the value
// the calibrator computes. The value it computed for the parameter's
// previous instance is reasonable too, but isn't built: what the first
// instance reads is open (undefined 129), and no no-value-yet point
// covers a calibrator's operand.
issue("calibrated-self", &["reject", "circular"])
