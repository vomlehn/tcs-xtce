// A SyncPattern whose pattern holds more than patternLengthInBits,
// such as the Element Description's 1ACFFC1D with a length of 8
// (contradictory 43): refused, or truncated from the left, as the
// schema says and tcs-xtce 0 read it.
was(
    "sync-pattern-length",
    &["reject", "truncate-left"],
    &["truncate-left"],
)
