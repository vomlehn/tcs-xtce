// What a CRC's reflectRemainder="true" does to its remainder
// (ambiguous 109): refused on a CRC of 2 bits or more, where the
// readings differ; its bits reversed, as tcs-xtce 0 read it; or its
// bytes swapped, refused on a CRC that isn't whole bytes.
was(
    "remainder-reflect",
    &["reject", "bit-reflect", "byte-swap"],
    &["bit-reflect"],
)
