// A float type's sizeInBits, written or left to its default of 32,
// narrower than what it may have to hold (ambiguous 25), which the
// schema calls a hint and the Element Description says should be at
// least the encoding's size: refused where the readings differ; the
// encoding or calibration deciding, as tcs-xtce 0 read it; or the
// size real, values rounded to it and one beyond its range refused.
was(
    "float-type-size",
    &["reject", "encoding-size", "type-size"],
    &["encoding-size"],
)
