// A finite number in a document too large for a double, such as
// 1E400 (undefined 99): refused, or read as an infinity of its sign,
// as XML Schema 1.1 and IEEE 754's overflow do and tcs-xtce 0 read it.
was("double-overflow", &["reject", "infinity"], &["infinity"])
