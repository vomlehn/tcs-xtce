// Algorithms whose outputs trigger, directly or through others, their
// own algorithm (undefined 130): refused where a packet triggers one,
// naming every link of the loop; or each algorithm run at most once
// for each update from outside, as tcs-xtce 0, in which an output
// triggers nothing, took it.
was(
    "algorithm-loop",
    &["reject", "once-per-update"],
    &["once-per-update"],
)
