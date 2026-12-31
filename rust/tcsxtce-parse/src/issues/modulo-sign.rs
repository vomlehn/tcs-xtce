// The sign of the operator %'s result (contradictory 30): refused
// where the operands may be of different signs, or floored, taking
// the divisor's, as tcs-xtce 0 read it, or truncated, as C's fmod.
was(
    "modulo-sign",
    &["reject", "floored", "truncated"],
    &["floored"],
)
