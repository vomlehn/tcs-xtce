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
* -
  - ``little-endian``
  - The data is taken as little-endian words, each word's bytes given to
    the CRC last byte first, as the attribute's annotation says. XTCE
    never says the size of the words, nor what is done with bits that
    don't fill one or with a ``direction``: ``data-reflect-word``,
    ``data-reflect-tail`` and ``data-reflect-direction`` say
    (`incomplete 23`_). Source: ``reflectData``'s annotation.
