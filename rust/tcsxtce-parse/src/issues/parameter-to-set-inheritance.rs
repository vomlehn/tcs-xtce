// How a meta-command's parameters to set combine with its base's
// (contradictory 75): refused where both give some; in the
// specification's appended order, a derived command's entry for a
// parameter a base sets taking the base's place or going after all
// the base's; or in the Element Description's prefixed order. Under
// every reading the derived command's entry overrides the base's for
// the same parameter, as the Element Description's Table 4-20 says.
issue(
    "parameter-to-set-inheritance",
    &[
        "reject",
        "base-first-in-place",
        "base-first-moved",
        "own-first-replace",
    ],
)
