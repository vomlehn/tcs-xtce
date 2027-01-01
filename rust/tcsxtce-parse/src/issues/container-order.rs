// An XTCE 1.2 container's own bit or byte order other than the
// default (contradictory 2): refused, the only reading. The schema says
// a container's BinaryEncoding may change the byte order, which rules
// out ignoring it, as the Green Book has it, but nothing says how that
// order combines with each entry's own, so no reading is reasonable.
issue("container-order", &["reject"])
