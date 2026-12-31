// What an Interlock or an alarm suspension waiting for a stage, or a
// parameter to set at it (the user, 2026-12-31, Q-asv-2), does when
// the command is sent with argument values that every verifier of
// the stage leaves out by its ArgumentRestrictionList, which arises
// under verifier-restricted:present-always (undefined 157; the user,
// 2026-12-25, Q471): refused; the stage never reached, the wait
// ending only at its timeout as a failure; or the stage taken as
// reached, and the wait released, at that timeout. never-reached and
// released-at-timeout need a report field through the bridges, not
// designed yet, and are in NOT_BUILT until then.
issue(
    "restricted-stage-empty",
    &["reject", "never-reached", "released-at-timeout"],
)
