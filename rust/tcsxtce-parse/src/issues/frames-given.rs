// Which frames a fixed frame stream gives (undefined 188; the user,
// 2026-12-22, Q-185-2 and Q189), XTCE saying only that the frames in
// Lock are good: refused at run time, at the input that would complete
// a frame whose pattern was found outside Lock; only the frames found
// in Lock; or those and the frame whose pattern takes the stream into
// Lock. tcs-xtce 0 gave also the frame before the locking one, which
// no reading gives.
issue(
    "frames-given",
    &["reject", "locked-only", "from-locking-frame"],
)
