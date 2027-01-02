// A MathOperationCalibrator's ParameterInstanceRefOperand naming the
// calibrated value of the parameter it calibrates, or its
// ThisParameterOperand, which the schema calls "the calibrator's value
// only" (ambiguous 5 and 23): refused; refused as a loop, the value the
// calibrator computes; or the value calibrated for the parameter's
// previous instance, the value the current value table holds for it
// before this instance is recorded, the first instance reading the
// parameter's initialValue (the user, 2027-01-01, Q-dp-13 and Q-dp-22),
// where no-value-yet-calibrator says what one with none reads.
issue("calibrated-self", &["reject", "circular", "previous-value"])
