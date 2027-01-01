// A leastSignificantByteFirst value of more than a byte that isn't
// whole bytes (undefined 3): refused, or read as groups of 8 bits from
// its start, each most significant bit first, the least significant
// group first, as partial-bit-order:octet-groups reads a
// leastSignificantBitFirst one. The layouts of space_packet_parser and
// Yamcs, which the schema rules out, are --match-implementation
// partial-byte-order:spp and partial-byte-order:yamcs.
issue("partial-byte-order", &["reject", "octet-groups"])
