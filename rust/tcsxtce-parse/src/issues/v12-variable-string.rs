// An XTCE 1.2 variable-size string with neither a LeadingSize nor a
// TerminationChar, which 1.2 doesn't say how to end (see docs/xtce-
// version-differences.rst, 1213-053): refused, or ended at a 00
// terminator.
issue("v12-variable-string", &["reject", "terminator-00"])
