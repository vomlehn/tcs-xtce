// An argument a concrete meta-command sends that has no initialValue and
// that no assignment fixes (undefined 37): refused, or sent as zero (or
// empty), as tcs-xtce 0's generated code read it; its run-time codec
// refused to pack it, which the pin tcsxtce-0 still does. A
// runtime-error reading, which needs a record of which values were
// set, is planned.
was("argument-no-value", &["reject", "zero"], &["zero"])
