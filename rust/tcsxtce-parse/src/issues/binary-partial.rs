// Binary data of a fixed size that isn't whole bytes (undefined 5):
// refused, or held right-aligned, as tcs-xtce 0 read it.
was(
    "binary-partial",
    &["reject", "right-aligned"],
    &["right-aligned"],
)
