// An Interlock's verificationProgressPercentage with
// verificationToWaitFor queued (contradictory 93), which the schema
// allows though a percentage complete is the ExecutionVerifier's alone:
// refused, the only reading, as a queued command has no progress to
// measure (the user, 2026-12-22, suite Q98). tcs-xtce 0 took it as
// given, which no reading gives, so tcsxtce-0 refuses it too.
issue("interlock-progress-queued", &["reject"])
