// A change per second with a spanOfInterestInSeconds (incomplete 30):
// refused, or the change since the latest sample at least that long
// before, per second, which needs a processor (see NOT_IMPLEMENTED).
issue("change-seconds-span", &["reject", "per-second"])
