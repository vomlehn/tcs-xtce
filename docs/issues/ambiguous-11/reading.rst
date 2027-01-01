11. .. _reading-ambiguous-11:

    **What** ``reflectData`` **reflects** (`ambiguous 11`_). By default
    tcs-xtce refuses as unsupported a CRC with ``reflectData="true"``
    (``--resolve-open data-reflect:reject``), as XTCE 1.3 gives it two
    meanings that compute different checksums. Under
    ``data-reflect:reflect-bits``, tcs-xtce 0's reading, the bits of each
    byte of the data are reflected, each byte taken least significant bit
    first, as ``CRCType``'s annotation says ("reverse the bit order in
    the incoming data", XTCE 1.3 schema, line 3921) and as in the usual
    model of CRCs; ``data-reflect:tcsxtce-0`` and ``all:tcsxtce-0`` give
    it too. How it combines with a ``direction`` is a separate point (see
    `reading-undefined-51`_), as is what ``reflectRemainder`` does (see
    `reading-ambiguous-109`_).

    Under ``data-reflect:little-endian`` the data is taken as
    little-endian, as the attribute's own annotation has it ("Endianness
    of the input data, true=little", line 3947): its words' bytes are
    given to the CRC last byte first. The size of the words, which XTCE
    never gives, and what follows from it are `incomplete 23`_, with
    settings of their own (see `reading-incomplete-23`_).

    In a document written in XTCE 1.2, which tcs-xtce converts to XTCE
    1.3 to read (see `Reading XTCE 1.2`_), ``reflectData="true"``
    reflects the bits of each byte, whatever ``--resolve-open
    data-reflect`` says. Why no option there: XTCE 1.2's ``reflectData``
    has no annotation of its own (XTCE 1.2 schema, line 3747), and the
    only text that gives it a meaning is ``CRCType``'s annotation, which
    reverses "the bit order in the incoming data" (lines 3737 and 3738).
    The attribute's annotation that calls it an endianness is new in
    XTCE 1.3, and so the point stays open for 1.3 documents alone.
