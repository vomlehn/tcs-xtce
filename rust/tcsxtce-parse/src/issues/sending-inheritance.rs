// The order of a meta-command's transmission constraints where more
// than one meta-command along its chain gives some (contradictory
// 90): refused; its own first, then each base's in turn, as the
// Element Description's Table 4-20 says and tcs-xtce 0 read it; or
// each base's first, the furthest base's first, as the schema says.
// An Interlock and alarm suspensions, which only the Element
// Description says how to inherit (undefined 57), are inherited as it
// says under every reading.
was(
    "sending-inheritance",
    &["reject", "inherit", "base-first"],
    &["inherit"],
)
