// An alarm with context alarms and no DefaultAlarm, where none of the
// contexts' criteria hold (incomplete 42): refused unless the
// contexts always match; the level normal, as tcs-xtce 0 gave it; or
// no level, the sample neither counted nor raising nor clearing an
// alarm, as Yamcs 5.14.2's ParameterAlarmChecker gives no monitoring
// result.
was(
    "context-none-active",
    &["reject", "normal", "no-level"],
    &["normal"],
)
