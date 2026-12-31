// Whether a parameter's initialValue is one of the values a negative
// instance read from the current value table counts back over
// (undefined 37; docs/cvt-design.rst, O4): refused; the first value
// recorded, as Yamcs reads it; or not counted, only values recorded
// after the table is made counting.
issue("initial-in-history", &["reject", "counts", "not-counted"])
