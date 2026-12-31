// useCalibratedValue on an argument's comparison (contradictory 38):
// refused where its raw and calibrated values differ; read as for a
// parameter, as the schema says and tcs-xtce 0 read it; or reversed
// for command arguments, as the Element Description says.
was(
    "argument-calibrated",
    &["reject", "as-telemetry", "reversed-for-commands"],
    &["as-telemetry"],
)
