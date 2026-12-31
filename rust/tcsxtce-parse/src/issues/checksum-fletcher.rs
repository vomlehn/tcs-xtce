// What fletcher4 to fletcher32 compute (incomplete 25): refused, or,
// for fletcher16 and fletcher32 only, RFC 1146's algorithm, A first;
// the sums modulo 2^k-1, B first, as tcs-xtce 0 computed them and
// the published values give them; or that with little-endian 16-bit
// words, as the fletcher crate's Fletcher-32 values are. Nothing
// defines fletcher4 or fletcher8.
was(
    "checksum-fletcher",
    &["reject", "a-first", "b-first", "b-first-little-endian"],
    &["b-first"],
)
