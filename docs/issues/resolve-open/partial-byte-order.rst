* - ``partial-byte-order``
  - ``reject``
  - A ``leastSignificantByteFirst`` value of more than a byte that isn't
    whole bytes is refused, as XTCE doesn't say how it is laid out
    (`undefined 3`_). The layouts of space_packet_parser and Yamcs,
    which earlier versions offered as ``padded-bytes-reversed`` and
    ``lsb-first-fill``, are ``--match-implementation
    partial-byte-order:spp`` and ``partial-byte-order:yamcs`` (see
    `reading-undefined-3`_).
* -
  - ``octet-groups``
  - The field is split into groups of 8 bits from its start, the last
    shorter, each sent most significant bit first, the least significant
    group first, as ``partial-bit-order:octet-groups`` lays out a
    ``leastSignificantBitFirst`` value, mirrored: a 12-bit field holding
    ``0xABC`` is ``BC A0``. Values of up to 128 bits.
