// More integer digits than a ToString's NumberFormat's
// maximumIntegerDigits allows (incomplete 13): refused where the type
// can have them, or refused where such a value is shown; none is ever
// dropped, and showing them all would pass that upper bound.
issue("number-format-overflow", &["reject", "value-error"])
