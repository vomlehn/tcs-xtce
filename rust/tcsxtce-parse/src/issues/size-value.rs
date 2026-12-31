// A size or count from a value that isn't an integer (undefined 71):
// refused, or taken when it is a whole number, decoding and encoding
// failing with BadSize otherwise.
issue("size-value", &["reject", "whole-number"])
