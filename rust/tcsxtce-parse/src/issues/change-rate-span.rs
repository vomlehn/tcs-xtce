// A change per second's spanOfInterestInSamples (contradictory 71):
// refused, or waited for, as the schema says and tcs-xtce 0 read it.
// The Element Description's reading, which ignores it, needs
// spanOfInterestInSeconds, which tcs-xtce doesn't implement.
was("change-rate-span", &["reject", "samples"], &["samples"])
