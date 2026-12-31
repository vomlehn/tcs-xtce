// A packet whose value of a parameter whose ParameterProperties give
// dataSource constant differs from its current value, its
// initialValue until a current value table keeps another (undefined
// 176; the user, 2026-12-26): decoding fails, or the packet's value
// is delivered, as tcs-xtce 0, which never read dataSource, did.
// `--match-implementation constant-changed:yamcs` delivers it but
// keeps the first value as the current one, as Yamcs does.
was(
    "constant-changed",
    &["runtime-error", "update"],
    &["update"],
)
