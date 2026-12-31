// The value of an algorithm's output of other than a float type
// (undefined 48): refused, the double the algorithm computes, as
// tcs-xtce 0 gave it, or a value of the output parameter's type.
was(
    "algorithm-output",
    &["reject", "double", "typed"],
    &["double"],
)
