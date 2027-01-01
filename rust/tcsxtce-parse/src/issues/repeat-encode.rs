// Whether encoding the copies of an argument entry with a RepeatEntry
// takes a value for each copy or one value for them all (ambiguous
// 107): refused where the count can be above 1; a value for each copy,
// as tcs-xtce 0 read it; or one value, written into every copy. The
// copies of a parameter or a container are each encoded from their own
// value, with no option, as the Element Description makes them samples
// of one place over time.
was(
    "repeat-encode",
    &["reject", "each-copy", "same-value"],
    &["each-copy"],
)
