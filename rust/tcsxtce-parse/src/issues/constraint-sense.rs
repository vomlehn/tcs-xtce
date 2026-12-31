// Which way a meta-command's TransmissionConstraint works
// (contradictory 64): refused; the command held while its condition is
// true, as the specification and the schema say; or held until it is
// true, as the Element Description says and Yamcs does. tcs-xtce gives
// the constraint to the application as data either way, with the
// reading; tcs-xtce 0 gave it without one, and its model called the
// condition one "that must hold before the command may be sent", which
// the pin reads as send-when-true.
was(
    "constraint-sense",
    &["reject", "block-when-true", "send-when-true"],
    &["send-when-true"],
)
