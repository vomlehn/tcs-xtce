// A comparison of the raw value of a parameter whose type has no data
// encoding (incomplete 31): refused, or its calibrated value compared
// as its raw value, since without an encoding nothing converts it.
issue("raw-no-encoding", &["reject", "calibrated-as-raw"])
