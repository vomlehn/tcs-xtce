// A terminated string whose size another value gives, by a
// DynamicValue or a DiscreteLookupList, with no terminator within
// that size (undefined 102): refused at run time, in decoding and in
// encoding a value that leaves no room for one, or the string taken
// to the end of the size, as tcs-xtce 0 read it. No reject: only a
// packet or value without the terminator relies on the point.
was(
    "missing-terminator",
    &["runtime-error", "fill-allocation"],
    &["fill-allocation"],
)
