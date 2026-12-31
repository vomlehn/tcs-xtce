// A parameter read before any value of it has been received
// (undefined 129), by a parameter's ValidityCondition that reads it
// from the current value table (undefined 168): refused; the
// validity left unjudged; the condition not holding, so the value is
// invalid; or holding, so it is valid.
issue(
    "no-value-yet-validity",
    &["reject", "not-evaluated", "false", "true"],
)
