* - ``partial-byte-order``
  - ``reject``
  - A ``leastSignificantByteFirst`` value of more than a byte that isn't
    whole bytes is refused, as XTCE doesn't say how it is laid out
    (`undefined 3`_).
* -
  - ``padded-bytes-reversed``
  - It is read as space_packet_parser reads it: its own bits, at its
    location, as a big-endian bit string, then its bytes, padded to
    whole bytes at the most significant end, reversed. A 13-bit field
    holding ``0 0001 0010 0011`` is ``0x2301``, so a value may need more
    bits than the field; encoding fails with ``OutOfRange`` for a value
    no bits read as. Values of up to 128 bits. space_packet_parser
    ignores ``bitOrder``, which XTCE defines, so a
    ``leastSignificantBitFirst`` one is left to ``partial-bit-order``,
    as every reading of this issue leaves it, unless
    ``--match-implementation bit-order:spp`` is given too.
* -
  - ``lsb-first-fill``
  - It is laid out as C bit fields are on a little-endian machine: each
    octet's bits numbered from its least significant end, the value's
    bits filling them from its least significant bit up, so a 12-bit
    field holding ``0xABC`` is ``BC 0A``. Its ``bitOrder`` must be
    absent; an explicit ``mostSignificantBitFirst`` is refused, and a
    ``leastSignificantBitFirst`` one is left to ``partial-bit-order``, as
    every reading of this issue leaves it. Such values share octets
    only with each other (see `reading-undefined-3`_). Values of up to
    64 bits.
* -
  - ``octet-groups``
  - The field is split into groups of 8 bits from its start, the last
    shorter, each sent most significant bit first, the least significant
    group first, as ``partial-bit-order:octet-groups`` lays out a
    ``leastSignificantBitFirst`` value, mirrored: a 12-bit field holding
    ``0xABC`` is ``BC A0``. Values of up to 128 bits.
