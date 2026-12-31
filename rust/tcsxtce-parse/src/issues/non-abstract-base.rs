// A container that isn't abstract and that another derives from,
// whose criteria may match a packet too (ambiguous 24): refused; the
// derived container, as tcs-xtce 0 took it; the base, decoding going
// no further down; or both, the derived container that also is its
// concrete bases.
was(
    "non-abstract-base",
    &["reject", "derived", "base", "both"],
    &["derived"],
)
