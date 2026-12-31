// An alarm with ranges of more than one kind, or with ranges, labels or
// patterns and also AlarmConditions or a CustomAlarm (undefined 41):
// refused, or the most severe level any of them gives, as tcs-xtce 0
// read it.
was("alarm-kinds", &["reject", "most-severe"], &["most-severe"])
