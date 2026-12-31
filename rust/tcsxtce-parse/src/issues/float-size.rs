// A float size the 1.3 schema says is only valid for other formats,
// such as a 16-bit TI or a 128-bit IBM float (contradictory 6):
// refused, or taken as the Green Book, which lists every size for
// every format, allows.
issue("float-size", &["reject", "any-listed-size"])
