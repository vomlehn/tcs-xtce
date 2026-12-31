// Where a BlockMetaCommand's step's argument values come from
// (undefined 60): refused where the step leaves one to an
// ArgumentAssignment or an initialValue; taken from any of them, as
// tcs-xtce 0 read it; or from the step only.
was(
    "block-step-values",
    &["reject", "any-source", "step-only"],
    &["any-source"],
)
