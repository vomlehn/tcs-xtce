// A ChangeAlarmRanges percentage change whose earlier sample is
// negative (incomplete 22): refused, the change divided by the
// sample's absolute value, as tcs-xtce 0 read it, or by the signed
// sample.
was(
    "percent-change-baseline-negative",
    &["reject", "absolute", "signed"],
    &["absolute"],
)
