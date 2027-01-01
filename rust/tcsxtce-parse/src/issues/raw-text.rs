// A comparison of the raw value of a number held as text (undefined
// 19): refused, or the raw value read as the number, or, as the Green
// Book converts a raw comparison's value to the encoding's data type,
// the raw value read as its text (text, not built yet).
issue("raw-text", &["reject", "number", "text"])
