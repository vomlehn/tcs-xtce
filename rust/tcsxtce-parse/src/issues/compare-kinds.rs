// A comparison of two values of different kinds, or of two integers
// of different types (undefined 79): refused; or, under numeric, an
// integer and a float, or two integers, compared as their values are,
// exactly. Other kinds have no reading: refused under either. tcs-xtce
// 0 compared two integers of different types as numeric does, with no
// option, and refused an integer against a float, so its pin is
// numeric, the reading that reads every document it read alike.
was("compare-kinds", &["reject", "numeric"], &["numeric"])
