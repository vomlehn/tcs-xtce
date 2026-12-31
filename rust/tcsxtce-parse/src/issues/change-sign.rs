// Whether a ChangeAlarmRanges compares the signed change or its
// absolute value (contradictory 27): refused unless every range is
// symmetric about zero, the signed change, as tcs-xtce 0 read it, or
// the absolute value.
was(
    "change-sign",
    &["reject", "signed", "absolute"],
    &["signed"],
)
