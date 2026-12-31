// The layout of BCD and packed BCD (undefined 11): every one
// refused, as no document lays out either; or a size of 4-bit groups,
// packed BCD a digit in each and BCD one in the low 4 bits of each
// byte, after one in the first 4 bits where the size isn't whole
// bytes. tcs-xtce 0 read whole bytes so, and refused other sizes,
// which tcsxtce-0 still does.
was("bcd-size", &["reject", "nibbles"], &["nibbles"])
