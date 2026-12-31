// Where an error check's bits stop (undefined 25): refused where
// bits may follow its field in what it covers, or, from the end,
// where the field isn't its last bitsFromReference bits; to the
// container's end, leaving the field out, as the Green Book's parity;
// or up to the field, as tcs-xtce 0 read it.
was(
    "check-span",
    &["reject", "exclude-field", "to-field"],
    &["to-field"],
)
