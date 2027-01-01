// A SizeInBits a derived container without one of its own inherits from
// a base (ambiguous 9; the Element Description's Table 4-19: "child gets
// parent's content if specified"). A derived container's own size
// counts its own entries only (the user's decision Q-dp-4, 2026-12-31),
// and nothing says what an inherited one counts (Q-dp-6, 2027-01-01):
// refused; counting the derived container's own entries, as its own
// would (inherit-literally); none, the derived container unsized
// (not-inherited); or the whole packet, its bases' entries too
// (whole-packet), as tcs-xtce 0 read it.
was(
    "inherited-size",
    &[
        "reject",
        "inherit-literally",
        "not-inherited",
        "whole-packet",
    ],
    &["whole-packet"],
)
