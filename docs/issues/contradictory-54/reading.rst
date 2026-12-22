54. .. _reading-contradictory-54:

    **What** ``signed`` **means, and its values** (`contradictory 54`_).
    tcs-xtce follows the schema: ``signed`` is a boolean that says whether a
    calibrated integer's value is signed, and the encoding alone says how the
    raw value is held. This covers ``BCD`` and ``packedBCD`` too: a signed
    type may have a BCD encoding, whose raw digits are unsigned, and a
    calibrator may give it negative values.

    A choice of readings, ``--resolve-open signed-encoding``, is planned
    though not yet implemented (see `Not implemented`_).
