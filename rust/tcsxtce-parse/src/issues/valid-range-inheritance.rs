// How an argument type's ValidRangeSet inherits its base type's
// (contradictory 81): refused where both have one, or replacing it,
// as tcs-xtce 0 read it, put before it, or bounded by it.
was(
    "valid-range-inheritance",
    &["reject", "intersect", "override", "prepend"],
    &["override"],
)
