// A parameter read before any value of it has been received
// (undefined 129), by an alarm's ContextMatch that reads it from the
// current value table (undefined 168; docs/cvt-design.rst, O2): a
// parameter with no initialValue that no packet has given yet.
// Refused; no alarm context judged, so the sample has no alarm level;
// the ContextMatch not holding; or holding. A wait doesn't fit, as
// the sample's level can't wait for a later packet.
issue(
    "no-value-yet-context",
    &["reject", "not-evaluated", "false", "true"],
)
