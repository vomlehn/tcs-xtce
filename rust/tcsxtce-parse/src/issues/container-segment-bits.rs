// Which bits of a container its ContainerSegmentRefEntry segments
// hold when they add up to more than the container (ambiguous 20):
// refused, or laid from the container's start, the last segment short,
// or counted back from its end, the first short. A short segment takes
// only the bits of the container it holds.
issue(
    "container-segment-bits",
    &["reject", "first-bits", "last-bits"],
)
