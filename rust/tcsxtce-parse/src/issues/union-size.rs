// A matched derived container, laid over the others (contradictory 22), that
// gives its own BinaryEncoding/SizeInBits, which 660.1-G-2 5.5 leaves out of
// the overlay's extent, given by the largest EntryList (incomplete 41; the
// user, 2026-12-22, Q214 D4, and 2026-12-30): refused, or each match's extent
// its own size where it gives one, from the included container's start, the
// overlay ending at the furthest.
issue("union-size", &["reject", "declared-size"])
