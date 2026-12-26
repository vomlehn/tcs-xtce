* - ``remainder-reflect``
  - ``reject``
  - A CRC of 2 bits or more with ``reflectRemainder="true"`` is refused
    as unsupported, as reversing its remainder's bits and swapping its
    bytes give different checksums (`ambiguous 109`_).
* -
  - ``bit-reflect``
  - The remainder's bits are reversed before the final XOR, as in the
    usual model of CRCs. It was the default before 1.0; ``tcsxtce-0``
    takes it. Source: ``CRCType``'s annotation.
* -
  - ``byte-swap``
  - The remainder's bytes are put in the other order before the final
    XOR; a CRC that isn't a whole number of bytes is refused as
    unsupported. Source: the ``reflectRemainder`` attribute's
    annotation.
