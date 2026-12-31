// What bitOrder leastSignificantBitFirst reverses in a value of more
// than a byte that is whole bytes (ambiguous 2): refused where the
// readings differ, the bits within each byte, as tcs-xtce 0 read it,
// or the whole value's bits.
was(
    "bit-order-scope",
    &["reject", "per-byte", "whole-value"],
    &["per-byte"],
)
