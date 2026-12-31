// BCD and packed BCD whose size isn't whole 4-bit groups (undefined
// 11): refused, the only reading so far.
issue("bcd-bits", &["reject"])
