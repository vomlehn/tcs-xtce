// A container entry that places a parameter whose ParameterProperties
// give dataSource derived, local or ground (undefined 170; the user,
// 2026-12-26): refused, or decoded and encoded from the packet as a
// telemetered parameter is, as tcs-xtce 0, which never read
// dataSource, did. A constant is telemetered, as the Green Book says,
// and no part of it. `--match-implementation packet-data-source:yamcs`
// takes a ground parameter as telemetered, as Yamcs does.
was(
    "packet-data-source",
    &["reject", "decode-as-telemetered"],
    &["decode-as-telemetered"],
)
