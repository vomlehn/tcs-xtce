// A MathOperationCalibrator's ParameterInstanceRefOperand naming the
// calibrated value of the parameter it calibrates (ambiguous 23):
// refused, or refused as a loop, the value the calibrator computes.
// The value it computed for the packet before is reasonable too, but
// would need values kept from packet to packet: it costs too much.
issue("calibrated-self", &["reject", "circular"])
