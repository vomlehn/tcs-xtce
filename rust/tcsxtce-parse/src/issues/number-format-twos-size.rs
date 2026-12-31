// The size a negative value's two's complement is taken at, for a
// type without an integer encoding, or with a calibrator (incomplete
// 16): refused, or the type's own sizeInBits.
issue("number-format-twos-size", &["reject", "type-size"])
