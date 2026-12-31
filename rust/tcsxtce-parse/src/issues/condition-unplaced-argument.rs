// A command's condition that compares, by ArgumentInstanceRef, an
// argument no entry of the command places (undefined 171; the user,
// 2026-12-26): refused, as tcs-xtce 0 refused it as unsupported; or
// the value the program gives the argument when it builds the command,
// which decoding can't know, for an entry's IncludeCondition.
// `--match-implementation condition-unplaced-argument:yamcs` includes
// the entry always, as Yamcs skips the IncludeCondition.
issue("condition-unplaced-argument", &["reject", "argument-value"])
