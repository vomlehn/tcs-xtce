// When a ParameterToSet with setOnVerification "failed" is made
// (undefined 154; the user, 2026-12-22, Q208, and 2026-12-24, Q417):
// refused, or made only when the command's FailedVerifier passes.
// A third reading, any-failure, made whenever the command's
// verification ends failed, is to come with end-on-timeout's fails
// reading, on which it rests. The point is reached by every such
// ParameterToSet; one on a command without a FailedVerifier reaches
// set-on-failed-unverified as well.
issue("set-on-failed", &["reject", "failed-verifier"])
