// A bitwise operator, which the XTCE schema says to use only on
// unsigned operands, with an operand that may be negative (undefined
// 47): refused, or the operands taken as 64-bit two's complement
// integers, as tcs-xtce 0 took them.
was(
    "bitwise-signed",
    &["reject", "twos-complement"],
    &["twos-complement"],
)
