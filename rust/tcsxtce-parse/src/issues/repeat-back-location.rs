// Which copy of an entry with a RepeatEntry a location back from its
// container's end or from the next entry places (undefined 177):
// refused where the count can be above 1; the last, the copies with
// the gaps between them ending there, as tcs-xtce 0 read it; or the
// first, the others following it.
was(
    "repeat-back-location",
    &["reject", "last-copy", "first-copy"],
    &["last-copy"],
)
