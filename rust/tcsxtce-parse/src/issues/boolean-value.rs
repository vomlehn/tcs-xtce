// A boolean's engineering value (ambiguous 22): every boolean type
// refused, true or false, as tcs-xtce 0 read it, or the text of its
// oneStringValue or zeroStringValue.
was(
    "boolean-value",
    &["reject", "boolean", "string"],
    &["boolean"],
)
