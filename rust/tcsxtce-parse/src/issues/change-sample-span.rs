// A ChangeAlarmRanges of a change per sample with a
// spanOfInterestInSamples above 1 (contradictory 88): refused, each
// sample judged by its change since the one that many before it, as
// the schema says and tcs-xtce 0 read it, that change divided by the
// span, or only one sample in every that many judged, as the Element
// Description says.
was(
    "change-sample-span",
    &["reject", "total", "per-sample", "decimate"],
    &["total"],
)
