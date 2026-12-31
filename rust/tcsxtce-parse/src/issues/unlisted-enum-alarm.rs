// The alarm level of an enumeration's raw value that no label lists,
// which unlisted-enum:accept keeps (undefined 46): refused where the
// type's encoding can hold one, or the alarm's defaultAlarmLevel, as
// tcs-xtce 0 read it, or a level of its own, one reading per level
// above normal, as the schema makes it an alarm case.
was(
    "unlisted-enum-alarm",
    &[
        "reject",
        "default-level",
        "watch",
        "warning",
        "distress",
        "critical",
        "severe",
    ],
    &["default-level"],
)
