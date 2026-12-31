// A ParameterToSet with setOnVerification "failed" on a command with
// no FailedVerifier, its bases' included (undefined 155; the user,
// 2026-12-22, Q211): refused, never made, or made at the command's
// release, as the Element Description's assumption that a missing
// verifier's stage is reached reads, and not again if the command
// then fails (Q250).
issue("set-on-failed-unverified", &["reject", "never", "assumed"])
