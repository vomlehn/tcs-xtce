// A zero integer part where a ToString's NumberFormat has a
// minimumIntegerDigits of 0 (incomplete 14): refused where the type
// can have one, or no integer digit shown, as .5, and 0 for zero.
issue("number-format-no-integer", &["reject", "bare-fraction"])
