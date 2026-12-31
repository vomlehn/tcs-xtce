// A leastSignificantBitFirst value of more than a byte that isn't
// whole bytes (undefined 3): refused, its bits sent least significant
// first as one string, or groups of 8 bits from its start, each
// least significant bit first, ordered as byteOrder says.
issue(
    "partial-bit-order",
    &["reject", "whole-value", "octet-groups"],
)
