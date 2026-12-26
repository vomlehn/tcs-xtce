* - ``data-reflect-direction``
  - ``reject``
  - Under ``data-reflect:little-endian``, a CRC with both
    ``reflectData="true"`` and a ``direction`` is refused as unsupported,
    as XTCE doesn't say how the direction goes with the data's byte order
    (`incomplete 23`_).
* -
  - ``independent``
  - The bytes are put in order first, and the direction is then taken as
    written: under ``leastSignificantBitFirst`` the bits of each byte so
    ordered are given to the CRC least significant first.
