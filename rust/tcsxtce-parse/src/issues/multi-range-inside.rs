// Whether the values between the bounds of an AlarmMultiRanges range
// of the outside form are normal, as the schema draws that form, or in
// no range, which it calls non-normal (ambiguous 26): refused where
// no other range covers such a value the type can have; normal; or in
// no range, at the level multi-range-outside chooses, as tcs-xtce 0
// read it.
was(
    "multi-range-inside",
    &["reject", "normal-inside", "unspecified-inside"],
    &["unspecified-inside"],
)
