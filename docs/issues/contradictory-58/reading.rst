58. .. _reading-contradictory-58:

    **Where an array's dimensions are sized** (`contradictory 58`_). tcs-xtce
    follows the XTCE 1.2 and 1.3 schemas: an array type gives its dimensions'
    sizes, and an entry's ``DimensionList`` takes a subset of them.

    Why no option: the XTCE 1.3 schema requires the type's ``DimensionList``
    (line 890) and lets an entry's only take a subset of it (lines 414 and 416),
    and the Element Description's own 2.3.2 (p. 2-2) lists the change; its
    description is XTCE 1.1's, which matters only for XTCE 1.1 documents,
    which tcs-xtce doesn't read.
