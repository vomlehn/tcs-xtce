// Which Unix sum command's checksum unix_sum is (ambiguous 115):
// refused, BSD's, as tcs-xtce 0 read it, or System V's.
was("checksum-unix-sum", &["reject", "bsd", "sysv"], &["bsd"])
