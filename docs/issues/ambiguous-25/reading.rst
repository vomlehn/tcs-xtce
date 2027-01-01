25. .. _reading-ambiguous-25:

    **What a float type's** ``sizeInBits`` **means** (`ambiguous 25`_).
    tcs-xtce takes a float parameter or argument type's ``sizeInBits``,
    written or left to its default of 32, as a hint that never changes a
    value: the encoding and the calibrator decide it, and it is held as a
    double, as tcs-xtce holds every float. A 32-bit type in a 64-bit
    float encoding keeps 0.1 at double precision, and 1e300, beyond a
    32-bit float's range, is kept, decoding and encoding; nothing is
    refused for a size narrower than what the type may have to hold.

    Why no option: the specification says a type's attributes,
    ``sizeInBits`` among them, "provide hints" on the precision needed,
    and that a ground system may hold values in formats "larger than the
    specified characteristics" (XTCE 1.3, 6.1.2.1); the schema calls the
    attribute an "Optional hint" about the size to use internally (XTCE
    1.3 schema, ``FloatDataType``'s ``sizeInBits``, line 3586, and
    ``ArgumentFloatDataType``'s, line 3544). The Element Description only
    recommends that a document's author choose a size that matches or
    exceeds what the encoding needs (660.1-G-2, 4.3.2.4.6.3, p. 4-95), and
    never says that a narrower size changes the value, so it doesn't
    contradict them. Earlier versions had a ``--resolve-open`` option for
    the point, ``float-type-size``, which refused such a type by default;
    its reading ``encoding-size``, tcs-xtce 0's, is what tcs-xtce now
    always does, and its reading ``type-size``, which rounded a 32-bit
    type's values to a 32-bit float's and refused those beyond its range,
    is gone, as it took a hint for a rule.
