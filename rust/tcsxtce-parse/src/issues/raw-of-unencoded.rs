// A comparison that reads, from the current value table, the raw
// value of a parameter whose raw value differs from its value, which
// a value no packet gave has none of until something encodes it
// (incomplete 35; docs/cvt-design.rst, O5): refused; worked out as
// packing would; or read as no value yet, which the condition's
// no-value-yet- point decides, as Yamcs comes out.
issue("raw-of-unencoded", &["reject", "encode", "no-value"])
