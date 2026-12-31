// Whether sending a command with a significance waits for someone to
// confirm it (contradictory 91): refused on a meta-command with one, or
// reported as required, as the Element Description says, or as left
// to the commanding system, as the specification says.
issue(
    "significance-confirm",
    &["reject", "confirm-required", "confirm-optional"],
)
