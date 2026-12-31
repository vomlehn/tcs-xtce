// Whether losing the lock on a stream AutoInvert has inverted undoes
// the inversion (ambiguous 114): refused wherever a stream has an
// AutoInvert, kept, as tcs-xtce 0 kept it, or undone.
was(
    "auto-invert-lock-loss",
    &["reject", "keep", "revert"],
    &["keep"],
)
