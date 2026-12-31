// Whether a BlockMetaCommand of more than one step is one packet or
// one for each step (ambiguous 110): refused, a packet for each, as
// tcs-xtce 0's block API gave its steps, or one joining them all.
was(
    "block-packets",
    &["reject", "per-step", "joined"],
    &["per-step"],
)
