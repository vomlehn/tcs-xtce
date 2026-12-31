// What an OnParameterUpdateTrigger counts as an update (ambiguous
// 104): refused where a packet triggers an algorithm only by one;
// every sample, as tcs-xtce 0 read it; or only a value that differs
// from the last, which needs a processor and isn't implemented.
was(
    "trigger-update",
    &["reject", "every-sample", "changed-value"],
    &["every-sample"],
)
