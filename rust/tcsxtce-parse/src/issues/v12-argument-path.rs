// An XTCE 1.2 argument reference that is a path, in an
// ArgumentAssignment's argumentName or an ArgumentRefEntry's or
// ArrayArgumentRefEntry's argumentRef, which 1.2 allows without saying
// what a path to an argument names (see docs/xtce-version-
// differences.rst, 1213-091 and 1213-094): refused, the only reading.
issue("v12-argument-path", &["reject"])
