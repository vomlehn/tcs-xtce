// The level an NRZ-M or NRZ-S stream's first bit is decoded against
// (undefined 29; the user, Q-349-2): refused, 0, as tcs-xtce 0 read
// it, or 1. Whether inverting the levels inverts it is start-level's.
was("start-level-value", &["reject", "zero", "one"], &["zero"])
