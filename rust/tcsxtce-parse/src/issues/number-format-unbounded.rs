// The fraction digits of a value where a ToString's NumberFormat has
// no maximumFractionDigits (ambiguous 103): refused where the type
// can have a fraction, or the fewest digits that read back as the
// same double.
issue("number-format-unbounded", &["reject", "shortest"])
