// An ArgumentAssignment whose argumentValue gives the whole value of an
// array or an aggregate argument, a form XTCE gives only for an
// initialValue (undefined 179; the user, 2026-12-26): refused, as
// tcs-xtce 0 refused it as invalid, or read as JSON, as an
// initialValue is, with every element and member given.
issue("assignment-whole-value", &["reject", "json"])
