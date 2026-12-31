// How a meta-command's Complete and Execution verifiers combine with
// its base's (contradictory 66): refused where both give some of
// one, or as the schema, the specification or the Green Book says.
issue(
    "verifier-inheritance",
    &[
        "reject",
        "base-first-all",
        "base-first-complete",
        "own-first-complete",
    ],
)
