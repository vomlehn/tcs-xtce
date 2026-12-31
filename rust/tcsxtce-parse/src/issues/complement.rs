// The operator ~ (contradictory 30), a "Bitwise not operation" whose
// result "can only be 0 or 1": refused, or the 64-bit complement, as
// tcs-xtce 0 read it, or a logical not, 1 for 0 and 0 otherwise.
was(
    "complement",
    &["reject", "bitwise", "logical"],
    &["bitwise"],
)
