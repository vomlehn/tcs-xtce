// An XTCE 1.2 ContextAlarm that defines no alarm, in a type whose
// DefaultAlarm defines one, which 1.3 reads as no alarm where its
// context matches and 1.2 doesn't say of (see docs/xtce-version-
// differences.rst, 1213-141, 1213-148 and 1213-157): refused, no alarm,
// or the DefaultAlarm's.
issue(
    "empty-context-alarm",
    &["reject", "no-alarm", "default-alarm"],
)
