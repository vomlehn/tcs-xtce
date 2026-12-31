// What sum8 to sum32 add (incomplete 24): refused, the octets modulo
// 2^n, as Jacksum's Sum8 to Sum32 do and tcs-xtce 0 did, or, for
// sum16 only, RFC 1071's Internet checksum.
was(
    "checksum-sum",
    &["reject", "octets", "ones-complement"],
    &["octets"],
)
