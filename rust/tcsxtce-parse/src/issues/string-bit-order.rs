// A string or binary encoding with bitOrder leastSignificantBitFirst
// (undefined 4): refused, or each byte's bits reversed, the size
// tag's as an integer, as tcs-xtce 0 read it.
was("string-bit-order", &["reject", "per-byte"], &["per-byte"])
