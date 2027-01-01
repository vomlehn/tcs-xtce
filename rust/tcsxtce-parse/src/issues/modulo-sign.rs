// The sign of the operator %'s result (contradictory 30): refused
// where the operands may not both be at least zero, or floored,
// taking the divisor's, as tcs-xtce 0 read it, or truncated, as C's
// fmod, or Euclidean, never below zero, the remainder of div.
was(
    "modulo-sign",
    &["reject", "floored", "truncated", "euclidean"],
    &["floored"],
)
