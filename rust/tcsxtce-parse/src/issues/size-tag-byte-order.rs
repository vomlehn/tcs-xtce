// Whether a string's byteOrder lays out its size tag (undefined 4):
// refused for a tag of more than a byte with leastSignificantByteFirst,
// or most significant byte first whatever byteOrder says, as tcs-xtce
// 0 read it, or as byteOrder says.
was(
    "size-tag-byte-order",
    &["reject", "most-significant-first", "as-declared"],
    &["most-significant-first"],
)
