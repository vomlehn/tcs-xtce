// Whether the value an algorithm computes is its output parameter's
// raw or engineering value, where the two differ: a calibrated
// integer or float, or, under algorithm-output:typed, an enumeration
// (undefined 100). Refused; the engineering value, as tcs-xtce 0
// gave it, an enumeration then refused, as no number is a label; or
// the raw value, its calibrator giving the engineering value.
was(
    "algorithm-output-value",
    &["reject", "engineering", "raw"],
    &["engineering"],
)
