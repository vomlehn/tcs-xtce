// An encoding with context calibrators and no DefaultCalibrator, where
// no context matches (undefined 94): refused unless the contexts
// always match, the raw value as the engineering value, as tcs-xtce 0
// read it, or the value refused.
was(
    "context-no-match",
    &["reject", "raw", "runtime-error"],
    &["raw"],
)
