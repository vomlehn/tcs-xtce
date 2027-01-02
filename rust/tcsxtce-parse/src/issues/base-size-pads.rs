// Whether the SizeInBits of a container a command's container extends, a
// base meta-command's CommandContainer or a container of a
// CommandContainerSet or of telemetry, pads that container's part of the
// command (ambiguous 9). Settled by the user's decisions Q-dp-26
// (2027-01-01) and Q-dp-27 (2027-01-02): it doesn't, as for telemetry,
// CommandContainer inheritance following the same rules (660.1-G-2,
// 4.4.5.2.3.4 c) and 4.4.5.2.4.9), the default and one of
// REJECT_NOT_DEFAULT; refused where the padding would be anything, for a
// user who wants to be told where the two differ; or padded, as tcs-xtce
// 0 did, offered only so that tcsxtce-0 gives what 0.x did.
was(
    "base-size-pads",
    &["not-padded", "reject", "padded"],
    &["padded"],
)
