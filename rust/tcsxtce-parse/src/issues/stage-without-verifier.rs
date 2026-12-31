// An Interlock or an alarm suspension waiting for a stage no verifier
// of the meta-command checks, or a parameter to set at one on a
// meta-command with some verifiers (incomplete 12; the user,
// 2026-12-27, Q-180-1): refused, or the stage taken as reached when
// the stage before it is, as tcs-xtce 0 took it, by analogy with the
// Element Description, which takes it as completed for a parameter to
// set but doesn't say when.
was(
    "stage-without-verifier",
    &["reject", "assumed"],
    &["assumed"],
)
