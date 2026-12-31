// An ArgumentAssignmentList that assigns an argument whole and an
// element or member of it (undefined 173; the user, 2026-12-26):
// refused, as tcs-xtce 0 refused it as not yet supported, or the whole
// value with each part assigned replacing its piece of it.
// `--match-implementation assignment-whole-and-part:yamcs` takes the
// whole value and leaves the parts out, as Yamcs does.
issue("assignment-whole-and-part", &["reject", "part-overrides"])
