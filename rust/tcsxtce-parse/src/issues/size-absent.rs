// A size or count from a value with an IncludeCondition (undefined
// 72): refused, or decoding and encoding failing with Missing when the
// value is absent, or, as the Green Book's "last decommutated value"
// reads it, the size the value last recorded gives (last-value, not
// built yet).
issue("size-absent", &["reject", "runtime-error", "last-value"])
