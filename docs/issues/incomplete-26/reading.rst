26. .. _reading-incomplete-26:

    **CRC parameters with bits above the width** (`incomplete 26`_). By
    default tcs-xtce refuses, as unsupported (``--resolve-open
    crc-parameter-bits:reject``), a ``CRC`` whose ``Polynomial``,
    ``InitRemainder`` or ``FinalXOR`` sets a bit above its ``width``,
    naming which. ``crc-parameter-bits:full-polynomial`` reads a
    ``Polynomial`` that sets bit ``width`` as written with its top term,
    x to the width, as Python's crcmod writes polynomials, and drops
    that bit: CRC-8's ``107`` reads as ``07``. Nothing tcs-xtce knows of
    gives a meaning to any other bit above the width, which is refused
    under either; tcs-xtce 0 cut every such bit off, which nothing
    defines, and so ``crc-parameter-bits:tcsxtce-0`` and
    ``all:tcsxtce-0`` refuse them too.
