// A finite value too large for an IEEE 754 encoding narrower than a
// double (undefined 98): refused at run time, when it is encoded, as
// out of range, or held as an infinity, as IEEE 754 rounds it and
// tcs-xtce 0 encoded it. No document is refused, as any such encoding
// may meet such a value.
was(
    "float-overflow",
    &["reject", "ieee-overflow"],
    &["ieee-overflow"],
)
