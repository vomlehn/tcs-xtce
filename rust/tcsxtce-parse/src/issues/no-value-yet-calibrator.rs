// A calibrator that reads its parameter's previous calibrated value,
// under calibrated-self:previous-value, where the parameter has no
// initialValue, so that its first instance has no previous value
// (undefined 129; the user, 2027-01-01, Q-dp-22): refused when the
// document is read; or the packet failing with NoValueYet, naming the
// parameter, as no-value-yet-decode:packet-error fails it.
issue("no-value-yet-calibrator", &["reject", "packet-error"])
