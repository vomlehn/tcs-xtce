// An integer constant with a 0x, 0o or 0b prefix (contradictory 46),
// which XTCE 1.2 allows and XTCE 1.3, "base 10 form", doesn't:
// refused, or read in the prefix's base, as tcs-xtce 0 read it.
was("integer-prefix", &["reject", "prefixed"], &["prefixed"])
