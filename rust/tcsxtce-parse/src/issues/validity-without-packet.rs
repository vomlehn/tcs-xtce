// A ValidityCondition on a parameter that no container holds, whose
// values come only from a command's ParameterToSet, an application's
// set or its initialValue (undefined 192; the user, 2026-12-25, Q472
// and Q480): refused; judged at each set; judged at each set and for
// its initialValue once, at processor start; or never judged, as
// tcs-xtce 0 read it, judging only what a packet gives. Only reject
// and never are implemented: the other two are a processor's.
was(
    "validity-without-packet",
    &["reject", "on-set", "on-set-and-initial", "never"],
    &["never"],
)
