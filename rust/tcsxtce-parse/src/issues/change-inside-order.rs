// The order of a change alarm's ranges in the inside form
// (incomplete 29), which ChangeAlarmRangesType gives for the outside
// form only: refused where an inside one has more than one range, or
// that order taken for the outside form only, inside ranges nesting
// as AlarmRangesType says, as tcs-xtce 0 read them.
was(
    "change-inside-order",
    &["reject", "outside-only"],
    &["outside-only"],
)
