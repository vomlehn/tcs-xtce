// Which dimension of an array of more than one varies fastest
// (contradictory 50): refused, or the last, as the schema says and
// tcs-xtce 0 read it, or the first, as the Element Description allows
// by agreement.
was(
    "array-order",
    &["reject", "row-major", "column-major"],
    &["row-major"],
)
