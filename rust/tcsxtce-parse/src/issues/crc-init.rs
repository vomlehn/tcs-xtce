// A CRC's InitRemainder (ambiguous 21): refused where it isn't zero,
// as only there do the readings differ; the value the direct register
// starts from, as tcs-xtce 0 read it; or the augmented register's.
was(
    "crc-init",
    &["reject", "direct-register", "augmented-register"],
    &["direct-register"],
)
