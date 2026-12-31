// An XTCE 1.2 CRC with no width, which 1.3 requires and 1.2 gives no
// rule for (see docs/xtce-version-differences.rst, 1213-029): refused,
// or 8 bits for each byte of the polynomial, which is wrong for a width
// that isn't a multiple of 8.
issue("v12-crc-width", &["reject", "from-polynomial"])
