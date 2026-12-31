// Bits above a CRC's width set in its Polynomial, InitRemainder or
// FinalXOR (incomplete 26): refused, or, for the Polynomial's bit
// `width` only, the x^width term, dropped, as crcmod writes
// polynomials. tcs-xtce 0 cut every such bit off, which nothing
// defines.
issue("crc-parameter-bits", &["reject", "full-polynomial"])
