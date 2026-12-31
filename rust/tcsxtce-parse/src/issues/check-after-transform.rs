// A check on a field in a transformed container whose size varies
// that covers bytes after the container (undefined 32): refused, the
// only reading so far.
issue("check-after-transform", &["reject"])
