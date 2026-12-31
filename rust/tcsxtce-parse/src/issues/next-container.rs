// A NextContainer in a SequenceContainer's RestrictionCriteria
// (contradictory 18), which leaves unsaid which packet must follow and
// what happens when another does: refused, or the container decoded
// only when asked for by name, never through its base, as tcs-xtce 0
// read it.
was(
    "next-container",
    &["reject", "direct-only"],
    &["direct-only"],
)
