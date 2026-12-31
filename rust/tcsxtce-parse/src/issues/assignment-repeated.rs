// An ArgumentAssignmentList of a BaseMetaCommand that assigns one
// argument, or one element or member of one, more than once (undefined
// 172; the user, 2026-12-26): refused, or the last assignment taking
// effect, as tcs-xtce 0 read it.
was(
    "assignment-repeated",
    &["reject", "last-wins"],
    &["last-wins"],
)
