// Whether a command has a verifier whose ArgumentRestrictionList
// leaves out the argument values it is sent with (undefined 156; the
// user, 2026-12-24, Q418 and Q422), where that decides whether it has
// a FailedVerifier, for set-on-failed and set-on-failed-unverified, or
// a verifier of a stage an Interlock or alarm suspension waits for, or
// a parameter to set is made at (the user, 2026-12-30, Q-asv-1), for
// stage-without-verifier: refused, or the verifier counted as
// present whatever its list, as tcs-xtce did before. A third reading,
// per-values, counting it as absent for the values its list leaves
// out, waits for a way to report a result that depends on the
// argument values.
issue("verifier-restricted", &["reject", "present-always"])
