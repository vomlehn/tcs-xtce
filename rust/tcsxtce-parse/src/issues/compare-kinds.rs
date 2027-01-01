// A comparison of two values of different kinds, or of two integers
// of different types (undefined 79): refused; or, under numeric, an
// integer and a float, or two integers, compared as their values are,
// exactly; or, under same-kind, two integers of different types
// compared as their values are, and an integer with a float refused as
// under reject. Other kinds have no reading: refused under each.
// tcs-xtce 0 compared two integers of different types with no option,
// and refused an integer against a float, so its pin is same-kind, the
// reading that does exactly that.
was(
    "compare-kinds",
    &["reject", "numeric", "same-kind"],
    &["same-kind"],
)
