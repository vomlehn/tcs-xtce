// A matched derived container, laid over the others (contradictory 22),
// whose own BinaryEncoding/SizeInBits its entries may run past (incomplete
// 41; the user, 2026-12-22, Q214 D4, and 2026-12-30). Where the size always
// holds them, the schema settles it as the container's extent (XTCE 1.3
// schema, line 3904). Refused, or its size its extent there too, counting
// its own entries from where they start (ambiguous 9, the user's decision
// Q-dp-4, 2026-12-31), the overlay ending at the furthest.
issue("union-size", &["reject", "declared-size"])
