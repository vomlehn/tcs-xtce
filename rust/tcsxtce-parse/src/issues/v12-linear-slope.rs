// An XTCE 1.2 LinearAdjustment with no slope, to which 1.2 gives no
// default (see docs/xtce-version-differences.rst, 1213-049): refused,
// or read as slope 1, 1.3's default.
issue("v12-linear-slope", &["reject", "slope-1"])
