// How many bits binary data of a fixed size that isn't whole bytes
// occupies (incomplete 6): refused where the readings differ, its
// SizeInBits exactly, the next entry following at once, as tcs-xtce 0
// read it, or its SizeInBits rounded up to whole bytes, the bits
// after the value's padding.
was(
    "binary-span",
    &["reject", "exact-bits", "whole-bytes"],
    &["exact-bits"],
)
