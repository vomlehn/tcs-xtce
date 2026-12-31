// An XTCE 1.2 Argument's initialValue where its type is an
// array or aggregate type, for which 1.2 lists no form (see docs/xtce-
// version-differences.rst, 1213-093): refused, or read as 1.3's JSON.
issue("v12-argument-initial-value", &["reject", "json"])
