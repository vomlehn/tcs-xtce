// Which value a calibrated type's ValidRange applies to
// (contradictory 35): refused, or the calibrated value, as tcs-xtce 0
// read it, or the raw value.
was(
    "valid-range-domain",
    &["reject", "calibrated", "raw"],
    &["calibrated"],
)
