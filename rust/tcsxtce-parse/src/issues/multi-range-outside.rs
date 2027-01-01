// The level of a value in no range of an AlarmMultiRanges (undefined
// 43): refused where one may be, or the level named; watch was
// tcs-xtce 0's. normal follows the schema's picture of the inside
// form, which ends in "+normal", over its words "non-normal".
was(
    "multi-range-outside",
    &[
        "reject", "normal", "watch", "warning", "distress", "critical",
        "severe",
    ],
    &["watch"],
)
