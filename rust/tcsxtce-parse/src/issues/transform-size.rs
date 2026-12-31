// A transformed container whose SizeInBits isn't whole bytes, or an
// included one without a SizeInBits (undefined 30): refused, the only
// reading so far.
issue("transform-size", &["reject"])
