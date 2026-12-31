// More integer digits than a ToString's NumberFormat's
// maximumIntegerDigits allows (incomplete 13): refused where the type
// can have them, refused where such a value is shown, or every digit
// shown; none is ever dropped.
issue(
    "number-format-overflow",
    &["reject", "value-error", "all-digits"],
)
