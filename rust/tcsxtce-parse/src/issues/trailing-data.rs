// A packet longer than its container (undefined 92): decoding a whole
// packet fails where bytes go on after it, or they are ignored, as
// tcs-xtce 0 did. No reject: any document can meet such a packet.
was(
    "trailing-data",
    &["runtime-error", "ignore-trailing"],
    &["ignore-trailing"],
)
