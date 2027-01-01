// When an alarm whose AlarmConditions or ContextMatch names another
// parameter is evaluated again (incomplete 17): refused where the
// other parameter comes in a packet without the alarm's own, as only
// there may the readings differ; on an update of its own parameter,
// with the other's latest value; or also on each update of a parameter
// it names, which needs a processor and isn't implemented. tcs-xtce 0's
// same-packet, which gave the other no value, is gone: the schema
// makes instance 0 the parameter's current value.
issue("alarm-reevaluation", &["reject", "own-update", "any-named"])
