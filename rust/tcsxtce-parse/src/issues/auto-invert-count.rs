// What an AutoInvert's badFramesToAutoInvert counts (ambiguous 114):
// refused wherever a stream has an AutoInvert, frames' worth of bits
// searched without finding the sync pattern, as tcs-xtce 0 counted, or
// failed attempts to verify a pattern found.
was(
    "auto-invert-count",
    &["reject", "bits-searched", "failed-verify"],
    &["bits-searched"],
)
