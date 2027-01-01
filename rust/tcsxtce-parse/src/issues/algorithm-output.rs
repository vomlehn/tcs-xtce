// The value of an algorithm's output of other than a float type
// (undefined 48): refused, or a value of the output parameter's type.
// tcs-xtce 0's reading, the double the algorithm computes whatever the
// type, is gone: a double such as 0.5 is no value of an integer,
// enumerated or boolean type.
issue("algorithm-output", &["reject", "typed"])
