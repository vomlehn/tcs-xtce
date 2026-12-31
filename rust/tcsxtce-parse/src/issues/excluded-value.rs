// A value a program gives, when encoding, for an entry whose
// IncludeCondition doesn't hold, so that the entry is left out of the
// packet (undefined 97): refused at run time, or dropped. No reject:
// only a value the program gives relies on the point, never the
// document, which nothing read can refuse without refusing every
// IncludeCondition.
issue("excluded-value", &["runtime-error", "ignore"])
