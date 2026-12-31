// A check from outside a transformed container, on a field inside it,
// that covers the container's bytes (undefined 74): refused, the only
// reading so far.
issue("check-into-transform", &["reject"])
