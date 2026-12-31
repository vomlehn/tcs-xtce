// A parameter whose ParameterProperties give dataSource constant with
// no initialValue, under constant-changed:runtime-error (undefined
// 176; the user, 2026-12-26): it has no current value to compare a
// packet's with until a current value table keeps one, so the
// document is refused, or the packet's value is delivered unchecked.
// A `first-packet` reading, checking each packet's value against the
// first one's, waits for the current value table. tcs-xtce 0, which
// never read dataSource, checked nothing.
was(
    "constant-no-initial",
    &["reject", "unchecked"],
    &["unchecked"],
)
