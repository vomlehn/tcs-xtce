3. .. _reading-undefined-3:

   ``byteOrder`` **for sizes that aren't whole bytes** (`undefined 3`_).
   tcs-xtce: a value of a byte or less has no byte order; a larger one
   that isn't whole bytes is laid out big endian and most significant bit
   first, and in any other order is refused by default, as nothing places
   its shorter group. ``--resolve-open partial-bit-order`` reads a least
   significant bit first one, a string's size tag included, in either
   byte order: ``whole-value`` as one string of bits, least significant
   first, and ``octet-groups`` as groups of 8 from the field's start, the last
   shorter, each least significant bit first, ordered as ``byteOrder``
   says (see Bit order under `Supported XTCE`_). Such a value is
   ``partial-bit-order``'s alone: no reading of ``partial-byte-order``
   reaches it, whatever its byte order, as theirs are layouts of a most
   significant bit first value; under ``partial-bit-order:reject`` it is
   refused whatever ``partial-byte-order`` says (the user's decision of
   2026-12-27).
   ``--resolve-open partial-byte-order:padded-bytes-reversed`` reads a most
   significant bit first, little-endian one as space_packet_parser does, of up
   to 128 bits; a least significant bit first one only with
   ``--match-implementation bit-order:spp`` too, which ignores
   ``bitOrder`` as space_packet_parser does, so that ``partial-bit-order``
   doesn't take it. ``--resolve-open partial-byte-order:octet-groups``
   reads a most significant bit first, little-endian one as
   ``partial-bit-order:octet-groups`` reads a least significant bit first
   one, mirrored: groups of 8 bits from the field's start, the last
   shorter, each most significant bit first, the least significant group
   first, so a 12-bit value holding ``0xABC`` at the start of an octet is
   ``BC A0``, the last octet's four least significant bits left to what
   follows; values of up to 128 bits. ``--resolve-open
   partial-byte-order:lsb-first-fill``
   reads a little-endian one by tcs-xtce's own reading, the layout of C bit
   fields on a little-endian machine: each octet's bits are numbered from
   its least significant end, and the value's bits fill them from its least
   significant bit up, on into the next octet, so a 12-bit value holding
   ``0xABC`` at the start of an octet is ``BC 0A``, the next such value
   starting at bit 4 of the second octet, counted from its least
   significant end. It
   is the layout ``--match-implementation partial-byte-order:yamcs``
   copies, but the departure ignores ``bitOrder`` entirely, and the reading
   doesn't. The reading numbers bits within each octet, which is the other
   reading of what ``bitOrder`` means (`ambiguous 1`_), not the one
   tcs-xtce takes elsewhere (`reading-ambiguous-1`_), where ``bitOrder``
   gives the order bits are sent in, and it sits uneasily with
   ``bitOrder``'s default, ``mostSignificantBitFirst``. So it reads only a
   value whose ``bitOrder`` is absent, taken as agreeing with it rather than
   as the schema's default; one with an explicit
   ``mostSignificantBitFirst`` is refused as unsupported, as that
   contradicts it, unless ``--match-implementation bit-order``, which
   ignores ``bitOrder``, is given too, and a ``leastSignificantBitFirst``
   one is ``partial-bit-order``'s, as above. Values of up to 64
   bits, as for the departure; a longer one is refused as unsupported.
   Such values may share octets with each other, as C bit fields do, but
   not with anything else: another field, padding or a fixed value is
   placed from an octet's most significant bit, and the two could
   overwrite each other's bits, so a packet where they may share one is
   refused as unsupported; a run of such values starts and ends on an
   octet boundary. Under ``unused-bits:must-be-zero``, the bits after a
   packet's last entry are checked where the layout leaves them: after
   such a value, its last octet's most significant bits, so that ``BC 0A``
   is read and written for the 12-bit ``0xABC`` above, its unused bits
   being the high half of ``0A``, which must be zero. A packet with such a
   value and other bits no entry occupies, such as a gap a location
   leaves, is refused, as those bits are checked where the stream places
   them, where the value's may be; so is one whose last octet may hold
   either such a value's bits or other bits, as which of its bits are
   unused depends on the data.
   Binary data of more than a byte that isn't whole bytes, least
   significant bit first, is refused as unsupported
   (``--resolve-open partial-bit-order-binary:reject``, its only resolution),
   whatever ``partial-bit-order`` says: no reasonable reading exists, as both
   of ``partial-bit-order``'s readings are of integers, and binary data has no
   most significant bit to order by.
