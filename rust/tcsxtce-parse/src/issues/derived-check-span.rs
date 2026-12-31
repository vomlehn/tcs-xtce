// What a derived container's own ErrorDetectCorrect covers where the
// container has no transform algorithms of its own and inherits at
// least one entry (undefined 159; the user, 2026-12-25): refused, or
// the whole packet, or the whole included container, from its start,
// inherited entries and all, as tcs-xtce 0 read it.
was(
    "derived-check-span",
    &["reject", "whole-packet"],
    &["whole-packet"],
)
