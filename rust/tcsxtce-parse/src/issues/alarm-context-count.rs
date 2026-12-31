// Whether a run of samples that minViolations or minConformance
// counts carries across a change of context (contradictory 83):
// refused where the readings may differ, or one count per parameter,
// shared by every alarm definition, as tcs-xtce 0 kept it.
was(
    "alarm-context-count",
    &["reject", "one-count"],
    &["one-count"],
)
