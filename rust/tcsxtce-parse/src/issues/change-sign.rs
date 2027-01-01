// Whether a time's ChangePerSecondAlarmRanges compares the signed
// change or its absolute value (contradictory 27), which its type
// doesn't say: refused unless every range is symmetric about zero, the
// signed change, as tcs-xtce 0 read it, or the absolute value, as a
// ChangeAlarmRanges compares it with no option, as the schema says.
was(
    "change-sign",
    &["reject", "signed", "absolute"],
    &["signed"],
)
