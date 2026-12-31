// An ErrorDetectCorrect check of a transformed container (undefined
// 27): refused, or its bytes before the transform, as tcs-xtce 0
// read it by default. A base container's check whose field is
// outside a derived container's entries transformed on their own,
// but whose bits run into them (the user, 2026-12-25, Q470): refused,
// or the bytes as sent, after the transform, which the pin gives, as
// tcs-xtce 0 read a packet's. `before` reads only the first, `after`
// only the second; a reading of the second before the transform
// would keep two copies of the bytes, as undefined 74's would.
was(
    "transform-check",
    &["reject", "before", "after"],
    &["before"],
)
