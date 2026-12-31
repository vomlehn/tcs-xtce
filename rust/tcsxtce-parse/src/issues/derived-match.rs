// Which of the containers derived from one, or the meta-commands
// derived from one, a packet is when the criteria of more than one
// hold (undefined 24 and 36): refused where the criteria of two
// aren't known to exclude each other; the first in document order;
// a decoding error when they both hold; or the one reached through
// the most derivations, each tried with its own entries decoded.
was(
    "derived-match",
    &["reject", "first", "runtime-error", "most-derived"],
    &["first"],
)
