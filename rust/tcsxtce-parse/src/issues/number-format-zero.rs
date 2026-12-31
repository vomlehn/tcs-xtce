// The prefix and suffix of zero and of negative zero (undefined 126):
// refused where the type can be zero and its format has a positive
// prefix or suffix, or zero with the positive ones and negative zero
// with the negative ones.
issue("number-format-zero", &["reject", "by-sign"])
