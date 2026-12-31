// A VariableFrameStream's flag (undefined 29; the user, Q-349-2):
// refused, or flagSizeInBits ones (or zeros) with a bit of the other
// kind on each side, and a bit of the other kind stuffed after
// flagSizeInBits - 1 in a row, as HDLC's is and as tcs-xtce 0 read it,
// the only reading found reasonable.
was("flag-pattern", &["reject", "hdlc"], &["hdlc"])
