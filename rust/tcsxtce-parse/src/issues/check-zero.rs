// What a fixed frame stream's Check does where checkToLockGoodFrames
// is 0 (incomplete 40; the user, 2026-12-22, Q189): refused; back to
// Lock at the time of the miss that took the stream there, so that the
// lock is never lost; or on to Search then. tcs-xtce 0 read 0 as 1,
// which no reading gives.
issue(
    "check-zero",
    &["reject", "relock-at-once", "search-at-once"],
)
