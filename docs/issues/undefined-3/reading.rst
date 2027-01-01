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
   ``--resolve-open partial-byte-order:octet-groups``
   reads a most significant bit first, little-endian one as
   ``partial-bit-order:octet-groups`` reads a least significant bit first
   one, mirrored: groups of 8 bits from the field's start, the last
   shorter, each most significant bit first, the least significant group
   first, so a 12-bit value holding ``0xABC`` at the start of an octet is
   ``BC A0``, the last octet's four least significant bits left to what
   follows; values of up to 128 bits.

   Two layouts other tools use are no readings of the point, as the
   texts rule them out, and are copied only as departures. Earlier
   versions offered them as the readings ``padded-bytes-reversed`` and
   ``lsb-first-fill`` of ``partial-byte-order``:

   * ``--match-implementation partial-byte-order:spp`` copies
     space_packet_parser (6.2.0, ``xtce/encodings.py``,
     ``IntegerDataEncoding._get_raw_value``): the field's own bits, read
     at its location as a big-endian number, then its bytes, padded to
     whole bytes at the most significant end, reversed, for a most
     significant bit first value of up to 128 bits. A 13-bit field
     holding ``0 0001 0010 0011`` is ``0x2301``, which needs 14 bits, so
     the value may need more bits than the field, while the schema's
     ``sizeInBits`` is, in its annotation's words, the "Number of bits to
     use for the raw encoding" (XTCE 1.3 schema,
     ``IntegerDataEncodingType``, line 4164; XTCE 1.2 schema, line 3928).
     Encoding fails with ``OutOfRange`` for a value no bits read as. A
     least significant bit first value is left to ``partial-bit-order``,
     as space_packet_parser ignores ``bitOrder``, unless
     ``--match-implementation bit-order:spp`` is given too.
   * ``--match-implementation partial-byte-order:yamcs`` copies Yamcs's
     layout, that of C bit fields on a little-endian machine: each
     octet's bits are numbered from its least significant end, and the
     value's bits fill them from its least significant bit up, on into
     the next octet, so a 12-bit value holding ``0xABC`` at the start of
     an octet is ``BC 0A``, the next such value starting at bit 4 of the
     second octet, counted from its least significant end. Sent most
     significant bit first, the value's bits are then not contiguous in
     the stream and what follows sits among them, where an entry with no
     location follows "contiguously from the last occupied bit of the
     previous entry" (XTCE 1.3 schema,
     ``LocationInContainerInBitsType``, line 587); sent least significant
     bit first, the value's first bit is its least significant, where
     ``bitOrder``'s default is ``mostSignificantBitFirst`` (660.1-G-2,
     4.3.2.2.5.2, p. 4-24). The departure ignores ``bitOrder``, and takes
     values of up to 64 bits; a longer one is refused as unsupported.
     Such values may share octets with each other, as C bit fields do,
     but not with anything else: another field, padding or a fixed value
     is placed from an octet's most significant bit, and the two could
     overwrite each other's bits, so a packet where they may share one is
     refused as unsupported; a run of such values starts and ends on an
     octet boundary. Under ``unused-bits:must-be-zero``, the bits after a
     packet's last entry are checked where the layout leaves them: after
     such a value, its last octet's most significant bits, so that
     ``BC 0A`` is read and written for the 12-bit ``0xABC`` above, its
     unused bits being the high half of ``0A``, which must be zero. A
     packet with such a value and other bits no entry occupies, such as a
     gap a location leaves, is refused, as those bits are checked where
     the stream places them, where the value's may be; so is one whose
     last octet may hold either such a value's bits or other bits, as
     which of its bits are unused depends on the data.

   Binary data of more than a byte that isn't whole bytes, least
   significant bit first, is refused as unsupported
   (``--resolve-open partial-bit-order-binary:reject``, its only resolution),
   whatever ``partial-bit-order`` says: no reasonable reading exists, as both
   of ``partial-bit-order``'s readings are of integers, and binary data has no
   most significant bit to order by.
