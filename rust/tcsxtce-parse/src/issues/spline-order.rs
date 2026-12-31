// A spline calibrator's order above 1, or points' orders that differ
// (ambiguous 6): refused, or each segment drawn through the point it
// starts at and those after it, as tcs-xtce 0 read it.
was("spline-order", &["reject", "per-segment"], &["per-segment"])
