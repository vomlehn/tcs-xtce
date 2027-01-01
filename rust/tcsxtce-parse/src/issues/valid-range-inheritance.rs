// How an argument type's ValidRangeSet inherits its base type's
// (contradictory 81): refused where both have one, or replacing it,
// as tcs-xtce 0 read it, or put before it. Bounding it by the base
// type's, the XTCE 1.1 schema's reading, is none in 1.2 and 1.3, whose
// argument ranges "define the universe of valid values".
was(
    "valid-range-inheritance",
    &["reject", "override", "prepend"],
    &["override"],
)
