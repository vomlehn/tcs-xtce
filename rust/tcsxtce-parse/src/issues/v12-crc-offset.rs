// An XTCE 1.2 CRC with no bitsFromReference, to which 1.2 gives no
// default (see docs/xtce-version-differences.rst, 1213-022): refused,
// or read as starting at the reference point itself, 1.3's default
// of 0.
issue("v12-crc-offset", &["reject", "zero-offset"])
