59. .. _reading-contradictory-59:

    **The form of a CRC's polynomial** (`contradictory 59`_). tcs-xtce follows
    the schema: the polynomial is ``hexBinary``.

    Why no option: a document must validate with the schema (XTCE 1.3, 6.3,
    p. 16), and the XTCE 1.3 schema's CRC ``Polynomial`` is ``hexBinary``
    (line 3924); the Element Description describes XTCE 1.1's form, which
    matters only for XTCE 1.1 documents, which tcs-xtce doesn't read.
