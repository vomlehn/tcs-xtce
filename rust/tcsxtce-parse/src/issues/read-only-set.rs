// A readOnly parameter set by a ParameterToSet, a meta-command's own
// or a base's (incomplete 28): refused, the only reading, as the user
// decided (2026-12-25, Q473) that no other is reasonable, since the
// XTCE 1.3 schema's annotation of readOnly makes such a parameter
// non-settable by anything that doesn't represent its data source,
// and a ParameterToSet doesn't.
issue("read-only-set", &["reject"])
