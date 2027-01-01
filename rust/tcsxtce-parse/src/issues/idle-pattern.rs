// A container's non-zero idlePattern where it may have bits no entry
// occupies (contradictory 21): refused, the only reading for now, as
// the schema puts the pattern in those bits and XTCE doesn't say how it
// is laid there. tcs-xtce 0's whole-container, which left the bits
// zero, is gone: the schema's text rules it out.
issue("idle-pattern", &["reject"])
