// Whether a string's sizes count its size tag or terminator
// (undefined 12): refused where a string has either; counted inside
// its fixed size, maxSizeInBits and the size another value gives, as
// tcs-xtce 0 read it; or counted apart, those sizes counting the
// characters alone, the size tag just before them and the terminator
// just after them.
was(
    "string-size-includes",
    &["reject", "counted-in", "counted-apart"],
    &["counted-in"],
)
