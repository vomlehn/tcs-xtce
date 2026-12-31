// A CustomAlgorithm without a TriggerSet (undefined 127): refused
// where a packet holds one of its inputs; never run by a packet, as
// tcs-xtce 0 read it; or run on an update of any of its inputs.
was(
    "trigger-none",
    &["reject", "never", "any-input"],
    &["never"],
)
