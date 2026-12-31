// A container's non-zero idlePattern where it may have bits no entry
// occupies (contradictory 21): refused, as the schema puts the
// pattern in those bits; or the pattern of a whole idle container,
// as the Element Description says and tcs-xtce 0 read it, which a
// packet codec never makes, leaving the bits zero.
was(
    "idle-pattern",
    &["reject", "whole-container"],
    &["whole-container"],
)
