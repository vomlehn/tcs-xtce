// Entries that may run past a container's BinaryEncoding/SizeInBits
// (incomplete 36; the user's decisions Q-178-1, 2026-12-30, and Q-dp-1,
// 2026-12-31): refused where they may, or decoding and encoding failing
// with BadSize where they do, as tcs-xtce 0 did. Reading the size as a
// floor that longer entries extend contradicts SizeInBits, the number of
// bits the container occupies, and is no reading.
was(
    "size-overrun",
    &["reject", "runtime-error"],
    &["runtime-error"],
)
