// An Interlock or an alarm suspension waiting for a stage no verifier
// of the meta-command checks, or a parameter to set at such a stage
// other than complete on a meta-command with some verifiers (incomplete
// 12; the user, 2026-12-27, Q-180-1, and 2026-12-31, Q-dp-3): refused,
// or the stage taken as reached when the stage before it is, as tcs-xtce
// 0 took it, by analogy with the Element Description, which takes it as
// completed for a parameter to set but doesn't say when. A parameter to
// set at complete is set once all the command's verifications have
// passed, as the schema says, with no option. failed-windows-close (the
// user, 2027-01-01, Q-dp-15 and Q-dp-24) reads only complete on a
// meta-command whose only verifiers are FailedVerifiers, for a parameter
// to set, an Interlock and an alarm suspension alike: reached once every
// FailedVerifier's check window has closed without its condition
// holding, and never if one holds, as the command then failed; it refuses
// everything else as reject does.
was(
    "stage-without-verifier",
    &["reject", "assumed", "failed-windows-close"],
    &["assumed"],
)
