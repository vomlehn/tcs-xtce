// A leastSignificantByteFirst value of more than a byte that isn't
// whole bytes (undefined 3): refused, read as space_packet_parser does,
// its bits padded to whole bytes at the most significant end and the
// bytes reversed, filling each octet from its least significant bit,
// as C bit fields are on a little-endian machine, or groups of 8 bits
// from its start, each most significant bit first, the least
// significant group first, as partial-bit-order:octet-groups reads a
// leastSignificantBitFirst one.
issue(
    "partial-byte-order",
    &[
        "reject",
        "padded-bytes-reversed",
        "lsb-first-fill",
        "octet-groups",
    ],
)
