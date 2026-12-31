// A checksum field that isn't an uncalibrated unsigned binary integer
// in whole bytes, most significant bit first (undefined 75): refused,
// or the check held in the field's raw bits.
issue("check-field", &["reject", "raw-bits"])
