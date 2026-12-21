* - ``data-reflect``
  - ``reject``
  - A CRC with ``reflectData="true"`` is refused as unsupported, as
    reflecting the bits of each byte of its data and taking its data as
    little-endian give different checksums (`ambiguous 11`_).
* -
  - ``reflect-bits``
  - The bits of each byte of the data are reflected, each byte taken
    least significant bit first, as in the usual model of CRCs. It was
    the default before 1.0; ``tcsxtce-0`` takes it. Source: ``CRCType``'s
    annotation.
