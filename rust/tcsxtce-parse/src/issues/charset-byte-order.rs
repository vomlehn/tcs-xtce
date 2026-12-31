// A character set's own byte order against byteOrder, written or
// the schema's default (contradictory 1): refused, the character
// set's, as tcs-xtce 0 read it, byteOrder's, or a written byteOrder's
// and otherwise the character set's.
was(
    "charset-byte-order",
    &["reject", "charset-wins", "attribute-wins", "written-wins"],
    &["charset-wins"],
)
