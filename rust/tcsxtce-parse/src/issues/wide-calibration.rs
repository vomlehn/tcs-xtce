// A calibrated integer type of more than 64 bits (undefined 22):
// refused, or calibrated in doubles and rounded to the type.
issue("wide-calibration", &["reject", "double"])
