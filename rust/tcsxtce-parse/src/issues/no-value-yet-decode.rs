// A parameter read before any value of it has been received
// (undefined 129), by a condition read as a packet is decoded or
// encoded -- an entry's IncludeCondition, a RestrictionCriteria, a
// context calibrator's ContextMatch or a DiscreteLookup's criteria --
// that reads it from the current value table (undefined 168;
// docs/cvt-design.rst, O2). Refused; the comparison not holding, as
// Yamcs reads it; holding; or the packet failing, naming the
// parameter. A wait doesn't fit: decoding can't wait for a later
// packet.
issue(
    "no-value-yet-decode",
    &["reject", "false", "true", "packet-error"],
)
