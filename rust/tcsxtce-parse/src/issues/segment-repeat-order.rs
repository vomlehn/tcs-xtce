// Which parts of a value the repeats of a segment entry with an order
// attribute are (undefined 87): refused, or numbered up from the
// order, as tcs-xtce 0 read it, or all at the order, in packet order.
was(
    "segment-repeat-order",
    &["reject", "count-up", "same"],
    &["count-up"],
)
