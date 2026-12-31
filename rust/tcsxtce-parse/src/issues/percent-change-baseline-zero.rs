// A ChangeAlarmRanges percentage change whose earlier sample is 0
// (incomplete 22): refused; an error, as tcs-xtce 0 read it -- the
// monitor reports PercentOfZero naming the value (the first, when
// more can't be judged), that sample has no level and is recorded
// but not counted toward minViolations, and the packet's other
// values are still judged (Q394, Q404); the change ranges raising
// nothing; or an infinite change, signed as the change is, and 0 for
// no change.
was(
    "percent-change-baseline-zero",
    &["reject", "error", "no-alarm", "infinite"],
    &["error"],
)
