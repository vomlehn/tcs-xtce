// Spline points out of increasing raw order, or two at one raw value
// (undefined 118): refused; sorted by raw value, each point's order
// moving with it, two at one raw value refused, as tcs-xtce 0 read
// it; or sorted so, the later of two at one raw value applying from
// that value on (step), or applying only above it, the earlier giving
// the value at it (step-above), which --match-implementation
// spline-point-order:yamcs gives too.
was(
    "spline-point-order",
    &["reject", "sort", "step", "step-above"],
    &["sort"],
)
