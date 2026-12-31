// A value taken through a MathOperationCalibrator the other way, from
// its engineering value to its raw value, as encoding a telemetry
// value does (undefined 151): refused at run time, the only reading
// so far, as XTCE never says how to invert one. No document is
// refused, as only packing a value from its engineering value meets
// it.
issue("math-calibrator-inverse", &["reject"])
