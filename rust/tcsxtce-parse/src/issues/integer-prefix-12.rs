// An XTCE 1.2 comparison's value with a 0x, 0o or 0b prefix, compared
// with an integer or a float (contradictory 46): XTCE 1.2's
// ComparisonType allows the prefixes (1.2 schema, line 4412) while its
// value is an xs:integer (line 4423), which has none. Read as the
// document is converted to XTCE 1.3, which allows none (1.3 schema,
// line 4686): refused, or read in the prefix's base and written in
// base 10, as tcs-xtce 0 read it.
was("integer-prefix-12", &["reject", "prefixed"], &["prefixed"])
