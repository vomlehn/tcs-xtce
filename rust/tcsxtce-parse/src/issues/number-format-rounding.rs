// A value with more fraction digits than its type's ToString's
// maximumFractionDigits allows (incomplete 11): refused where the type
// can have one, or rounded half to even, half towards positive
// infinity, or towards zero.
issue(
    "number-format-rounding",
    &["reject", "half-even", "half-up", "truncate"],
)
