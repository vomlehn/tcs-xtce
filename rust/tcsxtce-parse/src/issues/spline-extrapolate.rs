// A spline calibrator's extrapolate="true" (incomplete 8): refused
// where a segment at an end isn't flat, the end segment's
// interpolation extended past the points at both ends, as tcs-xtce 0
// read it, or the nearer end point's calibrated value.
was(
    "spline-extrapolate",
    &["reject", "end-segment", "clamp"],
    &["end-segment"],
)
