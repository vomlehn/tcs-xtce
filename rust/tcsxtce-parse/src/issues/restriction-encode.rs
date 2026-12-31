// Encoding a container whose RestrictionCriteria, its own or a base's
// or an included container's, fix a value the program leaves unset
// (incomplete 7): refused, the value filled in, as tcs-xtce 0 did, or
// refused as not given. Only the run-time codec meets it: generated
// code writes each such value as a constant, under every reading.
was(
    "restriction-encode",
    &["reject", "fill-missing", "must-give"],
    &["fill-missing"],
)
