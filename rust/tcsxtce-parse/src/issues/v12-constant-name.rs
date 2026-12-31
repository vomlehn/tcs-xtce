// An XTCE 1.2 algorithm's Constant with no constantName, which 1.3
// requires and 1.2 never says how an unnamed constant reaches the
// algorithm (see docs/xtce-version-differences.rst, 1213-006): refused,
// the only reading.
issue("v12-constant-name", &["reject"])
