// Whether a Variable string's maxSizeInBits counts its size tag or
// terminator (undefined 12): refused; counted inside maxSizeInBits and
// the size another value gives, as tcs-xtce 0 read it; or counted
// apart, maxSizeInBits counting the characters alone, the size tag just
// before them and the terminator just after them. A fixed size always
// counts them, as FixedValue is the string's whole size in its
// container.
was(
    "string-size-includes",
    &["reject", "counted-in", "counted-apart"],
    &["counted-in"],
)
