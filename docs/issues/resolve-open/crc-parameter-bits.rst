* - ``crc-parameter-bits``
  - ``reject``
  - A ``CRC`` whose ``Polynomial``, ``InitRemainder`` or ``FinalXOR``
    sets a bit above its ``width`` is refused as unsupported
    (`incomplete 26`_).
* -
  - ``full-polynomial``
  - A ``Polynomial``'s bit ``width`` is its top term, and dropped; any
    other bit above the width is still refused. Source: crcmod.
