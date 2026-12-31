// A ParameterSet's ParameterRef, which includes a parameter defined
// in another SpaceSystem (undefined 69): refused where a name finds a
// parameter only by way of one; the parameter found under its own
// name in the ParameterRef's SpaceSystem too; or no effect on names,
// as tcs-xtce 0, which skipped one, read it.
was(
    "parameter-set-ref",
    &["reject", "also-here", "ignore"],
    &["ignore"],
)
