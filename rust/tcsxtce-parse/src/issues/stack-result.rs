// A MathOperation that leaves more than one value on its stack
// (undefined 131): refused, or the value on top. One that leaves none,
// or whose operator finds too few operands, is invalid.
issue("stack-result", &["reject", "top"])
