// Whether decoding checks a FixedValueEntry (undefined 10): refused,
// or not checked, as tcs-xtce 0 read it, or a packet whose bits
// differ from the value refused with InvalidValue.
was(
    "fixed-value-check",
    &["reject", "ignore", "check"],
    &["ignore"],
)
