// An alarm or ValidityCondition of a packet's parameter that reads,
// from the current value table, a parameter an algorithm computes
// (undefined 185; docs/cvt-design.rst, O6): refused; the algorithms
// run first and their outputs judged with the packet's values; or
// judged with the outputs earlier packets gave, the algorithms run
// after, as Yamcs orders it. Only reject is implemented: the others
// need a processor that runs algorithms.
issue(
    "derivation-order",
    &["reject", "after-derivation", "before-derivation"],
)
