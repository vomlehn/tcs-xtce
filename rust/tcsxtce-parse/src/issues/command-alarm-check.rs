// Whether the alarm of a value of a CommandMetaData's parameter type
// that is set, by a ParameterToSet or by the application to pack it,
// rather than decoded, is checked (undefined 153): refused; checked
// each time it is set; or checked only on a decoded value. tcs-xtce 0
// ignored ParameterToSetList and judged alarms only on unpacking, so
// the pin gives decode-only, which refuses a CustomAlarm, as the schema
// says one triggers on changes to the parameter.
was(
    "command-alarm-check",
    &["reject", "on-set", "decode-only"],
    &["decode-only"],
)
