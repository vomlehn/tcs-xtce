// Whether an NRZ-M or NRZ-S stream whose levels are inverted, by its
// inverted or its AutoInvert under invert-target:levels, inverts its
// starting level too (undefined 184; the user, Q-337-2): refused, the
// starting level 0 after the inversion, or 0 as the line gives it,
// inverted with the other levels. tcs-xtce 0 inverted the levels for
// inverted from a start of 0 after the inversion, so tcsxtce-0 takes
// after-inversion; it also takes invert-target:reject, which refuses
// such a stream first.
was(
    "start-level",
    &["reject", "after-inversion", "before-inversion"],
    &["after-inversion"],
)
