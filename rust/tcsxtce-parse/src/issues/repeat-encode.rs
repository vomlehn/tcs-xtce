// Whether encoding the copies of an entry with a RepeatEntry takes a
// value for each copy or one value for them all (ambiguous 107):
// refused where the count can be above 1; a value for each copy, as
// tcs-xtce 0 read it; or one value, written into every copy.
was(
    "repeat-encode",
    &["reject", "each-copy", "same-value"],
    &["each-copy"],
)
