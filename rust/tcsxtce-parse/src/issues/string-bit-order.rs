// A string encoding with a size tag and bitOrder leastSignificantBitFirst
// (undefined 4): refused, or the size tag an integer in the string's bit
// order, as tcs-xtce 0 read it. A string's or binary data's own bytes
// are each least significant bit first, with no option, as the Element
// Description has it (4.3.2.2.5.4, p. 4-26).
was("string-bit-order", &["reject", "per-byte"], &["per-byte"])
