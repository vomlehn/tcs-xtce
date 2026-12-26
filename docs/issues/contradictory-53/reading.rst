53. .. _reading-contradictory-53:

    ``changeThreshold`` **called a flag** (`contradictory 53`_). tcs-xtce
    follows the schema, whose reader takes a number, and otherwise ignores
    ``changeThreshold``, which changes no bits.

    Why no option: tcs-xtce computes nothing from ``changeThreshold``, so none
    of its output depends on the reading; the schema's types (XTCE 1.3 schema,
    lines 4075 and 4167) decide only what a document may hold.
