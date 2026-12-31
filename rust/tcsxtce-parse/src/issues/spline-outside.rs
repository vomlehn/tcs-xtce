// A raw value outside the points of a spline calibrator whose
// extrapolate is false (undefined 96): refused at run time, in
// decoding and encoding, or the nearer end point's calibrated value.
// No reject: only a value outside relies on the point.
issue("spline-outside", &["runtime-error", "clamp"])
