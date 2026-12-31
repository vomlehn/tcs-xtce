// A comparison of a value that may be absent with another value of
// the packet or with a constant (undefined 34): refused, absent below
// every value and equal to another absent one, or false. tcs-xtce 0
// read a comparison with a constant as optional does, and refused one
// with another value, which tcsxtce-0 still does.
was(
    "absent-compare",
    &["reject", "absent-lowest", "false"],
    &["absent-lowest"],
)
