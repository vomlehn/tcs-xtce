// A date and time without a time zone, for a time counted from a
// TAI, J2000 or GPS epoch (undefined 17): refused, or read as UTC,
// or read as a time of the epoch's own scale, TAI, TT or GPS time.
issue("time-zone", &["reject", "utc", "epoch-scale"])
