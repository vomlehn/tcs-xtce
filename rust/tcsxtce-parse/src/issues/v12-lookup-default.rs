// An XTCE 1.2 DiscreteLookupList with no defaultValue, which 1.3
// requires, and 1.2 doesn't say what happens when no lookup matches (see
// docs/xtce-version-differences.rst, 1213-047): refused; the reading
// that fails the decoding or encoding then can't be written in 1.3 and
// isn't available yet.
issue("v12-lookup-default", &["reject"])
