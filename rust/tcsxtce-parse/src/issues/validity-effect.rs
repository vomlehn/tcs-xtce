// What a false ValidityCondition does (undefined 119): refused on a
// parameter that feeds an alarm, an algorithm, another parameter's
// alarm context or ValidityCondition, or a context calibrator's
// match; the value marked invalid alone; also given no alarm level
// and not counted by the alarm monitor, as tcs-xtce 0 read it; also
// absent to algorithms and to the alarm contexts and ValidityConditions
// of other parameters; or also absent to context calibrators' matches.
was(
    "validity-effect",
    &[
        "reject",
        "mark-only",
        "no-alarm",
        "withhold",
        "withhold-calibration",
    ],
    &["no-alarm"],
)
