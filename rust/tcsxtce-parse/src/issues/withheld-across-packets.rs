// A condition that reads, from the current value table, a parameter
// whose ValidityCondition withholds its value under --resolve-open
// validity-effect:withhold or withhold-calibration (undefined 119;
// docs/cvt-design.rst, O3): refused; read as no value, which the
// condition's no-value-yet- point decides; or the latest value that
// was valid.
issue(
    "withheld-across-packets",
    &["reject", "no-value", "last-valid"],
)
