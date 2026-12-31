// A condition on a parameter that an entry before it holds, which
// the packet leaves out, such as an entry whose IncludeCondition
// doesn't hold (undefined 37; docs/cvt-design.rst, O7): refused; the
// packet's value absent, which absent-compare reads, as tcs-xtce 0
// read it; or the current value table's, the value from the last
// packet that held it, as Yamcs reads it.
was(
    "left-out-read",
    &["reject", "absent", "last-value"],
    &["absent"],
)
