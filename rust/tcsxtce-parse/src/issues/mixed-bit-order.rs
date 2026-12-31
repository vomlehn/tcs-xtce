// Fields of different bitOrder that may share a byte (undefined 2):
// refused, or the byte's bits numbered one way for all of them, as
// tcs-xtce 0 read it.
was(
    "mixed-bit-order",
    &["reject", "share-octet"],
    &["share-octet"],
)
