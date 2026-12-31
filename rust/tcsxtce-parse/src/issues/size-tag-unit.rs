// What a string's size tag counts (undefined 12): refused in any
// character set, as the readings give different tags in each; the
// string's bytes, as tcs-xtce 0 read it; its bits; or its characters,
// a byte order mark not among them.
was(
    "size-tag-unit",
    &["reject", "bytes", "bits", "characters"],
    &["bytes"],
)
