// Which way the calibrator of an argument type, or of a parameter type
// in a CommandMetaData, runs (contradictory 57):
// refused unless it is its own inverse, from the raw value to the
// engineering value, inverted to encode, as tcs-xtce 0 read it, or
// from the engineering value to the raw value.
was(
    "command-calibrator",
    &["reject", "invert", "direct"],
    &["invert"],
)
