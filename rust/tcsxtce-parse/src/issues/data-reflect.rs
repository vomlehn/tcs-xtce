// What a CRC's reflectData="true" does to its data (ambiguous 11):
// refused, the bits of each byte reflected, as the usual model of
// CRCs and tcs-xtce 0 read it, or the data taken as little-endian
// words, as the three below say.
was(
    "data-reflect",
    &["reject", "reflect-bits", "little-endian"],
    &["reflect-bits"],
)
