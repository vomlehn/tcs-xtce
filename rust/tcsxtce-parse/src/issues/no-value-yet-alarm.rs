// A parameter read before any value of it has been received
// (undefined 129), in each context that may read one: another
// parameter's AlarmConditions or CustomAlarm, a custom criterion, a
// TransmissionConstraint's condition, an algorithm's input (a
// periodic trigger's too), a ContextSignificance's condition and a
// TimeAssociation's time. A value withheld under --resolve-open
// validity-effect is a value that isn't there: reject refuses an
// alarm or a custom criterion given one. tcs-xtce evaluates none of
// the other contexts, so reject refuses nothing there yet; the other
// readings, which need a processor or aren't built yet, are refused
// as not implemented (see NOT_IMPLEMENTED).
issue(
    "no-value-yet-alarm",
    &["reject", "not-evaluated", "false", "true", "wait"],
)
