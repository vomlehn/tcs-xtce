// A binary initialValue shorter than its size (incomplete 2): refused,
// or padded with zeros at the front.
issue("initial-binary-short", &["reject", "pad"])
