// An ArgumentAssignment to an element of an array argument whose size
// is known only when the command is sent (undefined 175; the user,
// 2026-12-26): refused, as tcs-xtce 0 refused it as not yet supported,
// or accepted, with an array too short to hold the element a run-time
// error when the command is sent.
issue(
    "assignment-variable-element",
    &["reject", "refuse-if-short"],
)
