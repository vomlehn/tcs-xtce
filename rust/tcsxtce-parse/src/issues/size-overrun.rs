// Entries that may run past a container's BinaryEncoding/SizeInBits
// (incomplete 36; the user's decision Q-178-1, 2026-12-30): refused
// where they may, or decoding and encoding failing with BadSize
// where they do, as tcs-xtce 0 did, or the size a floor that longer
// entries extend.
was(
    "size-overrun",
    &["reject", "runtime-error", "entries-win"],
    &["runtime-error"],
)
