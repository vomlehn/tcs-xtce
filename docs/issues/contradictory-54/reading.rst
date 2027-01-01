54. .. _reading-contradictory-54:

    **What** ``signed`` **means, and its values** (`contradictory 54`_).
    The XML form is not in doubt: tcs-xtce reads ``signed`` as the
    schema's ``xs:boolean``, ``true`` or ``false``. It describes the
    engineering value, never the raw encoding: an integer type's value is
    its encoding's, whatever ``signed`` says, for argument and parameter
    types alike, calibrated or not. An 8-bit ``twosComplement`` ``FF`` is
    -1 for ``signed="false"`` too, and an ``unsigned`` ``FF`` is 255 for
    ``signed="true"``, the schema's default; a signed type on a ``BCD``
    or ``packedBCD`` encoding reads its digits as they are. A calibrated
    type's ``signed`` is the sign of the value its calibrator gives.

    Why no option: the schema's annotation of ``signed`` says it is about
    the engineering value and "should not be confused with the encoding
    type for the raw value" (XTCE 1.3 schema, lines 3617 and 3664; XTCE
    1.2 schema, lines 3464 and 3511), and the specification makes a
    type's attributes hints on how the value is stored (XTCE 1.3,
    6.1.2.1). Reading the raw bits as ``signed`` says is the confusion
    the annotation warns against. The Element Description's tables pair
    ``signed`` with the encoding, but they also list signed BCD
    encodings (660.1-G-2, Table 4-7, p. 4-112), which reading the bits by
    ``signed`` couldn't hold, so they don't make ``signed`` govern the
    raw value. Earlier versions had a ``--resolve-open`` option for the
    point, ``signed-encoding``, whose default, ``keep-raw``, tcs-xtce 0's
    reading, is what tcs-xtce now always does; its reading ``wrap``, which
    read the encoding's bits as the type's ``signed`` says, and its
    ``reject`` are gone.
