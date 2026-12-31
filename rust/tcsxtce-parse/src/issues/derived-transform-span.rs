// Which entries a derived container's transform algorithms cover
// where it inherits at least one entry, or, abstract and included,
// has derived containers matched after it (undefined 160; the user,
// 2026-12-25, Q459 and Q465-Q469): refused; its own entries only, the
// inherited ones and the derived arms read as they stand, the pin's
// reading everywhere; or the whole container, only for one a
// ContainerRefEntry includes. tcs-xtce 0 read a packet's as its own
// entries and an included container's as the whole container.
was(
    "derived-transform-span",
    &["reject", "own-entries", "whole-container"],
    &["own-entries"],
)
