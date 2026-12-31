// An alarm with minViolations or minConformance above 1 that can raise
// more than one level (undefined 44): refused, or each sample in alarm
// setting the level at once once it is raised, up or down, as
// tcs-xtce 0 read it.
was(
    "alarm-level-change",
    &["reject", "immediate"],
    &["immediate"],
)
