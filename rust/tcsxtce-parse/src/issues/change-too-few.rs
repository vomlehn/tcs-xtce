// What a change alarm gives a sample with fewer than
// spanOfInterestInSamples samples before it (incomplete 18): refused,
// normal, as tcs-xtce 0 read it, or no level at all.
was(
    "change-too-few",
    &["reject", "normal", "no-level"],
    &["normal"],
)
