// A negative value shown in a hexadecimal, octal or binary numberBase
// by its type's ToString (incomplete 11): refused where the type can
// have one, its sign and magnitude, or its two's complement at the
// size of the type's integer encoding.
issue(
    "number-format-negative",
    &["reject", "sign-magnitude", "twos-complement"],
)
