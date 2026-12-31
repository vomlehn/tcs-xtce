// When an alarm whose AlarmConditions or ContextMatch names another
// parameter is evaluated again (incomplete 17): refused where the
// other parameter comes in a packet without the alarm's own, as only
// there may the readings differ; on an update of its own parameter,
// with the other's latest value; also on each update of a parameter
// it names, which needs a processor and isn't implemented; or only
// with values from the same packet, as tcs-xtce 0 evaluated it.
was(
    "alarm-reevaluation",
    &["reject", "own-update", "any-named", "same-packet"],
    &["same-packet"],
)
