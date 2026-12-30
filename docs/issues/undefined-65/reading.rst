65. .. _reading-undefined-65:

    **A type with another kind's data encoding** (`undefined 65`_).
    tcs-xtce refuses as unsupported each pair of type and data encoding that
    the schema allows and nothing says how the value converts to and from:
    an integer type with a ``FloatDataEncoding`` and no calibrator, or
    with a ``BinaryDataEncoding``; a float type with a ``BinaryDataEncoding``; an
    enumeration with a ``FloatDataEncoding``, a ``StringDataEncoding`` or a
    ``BinaryDataEncoding``; a boolean with a ``FloatDataEncoding`` or a
    ``BinaryDataEncoding``; a string type with an ``IntegerDataEncoding`` or
    a ``FloatDataEncoding``; and a binary type with an
    ``IntegerDataEncoding``, a ``FloatDataEncoding`` or a
    ``StringDataEncoding`` (``--resolve-open encoding-kind:reject``, the
    only resolution). No reasonable reading exists, as nothing says how a
    value of one kind becomes the bits of another, such as an integer as a
    float's bits or as raw bytes. A number held as text is
    `reading-undefined-19`_; a boolean held as text, a float with an
    ``IntegerDataEncoding`` and a string held as binary data are read as
    `Supported XTCE`_ says.

    An integer type with a ``FloatDataEncoding`` that has a calibrator, a
    ``DefaultCalibrator`` or a ``ContextCalibratorList``, is read as an
    integer type with an ``IntegerDataEncoding`` and a calibrator is (the
    user, 2026-12-29), as the Element Description gives the calibrators of
    both encodings to integer types (660.1-G-2, 4.3.2.2.6.1, p. 4-39) and
    the schema's ``BaseDataType`` (XTCE 1.3, line 3203) lets an integer
    type have either. Decoding gives the float the encoding holds, in any
    float format tcs-xtce reads, to the calibrator, and rounds the double
    it gives to an integer as ``--resolve-open calibrated-rounding`` says
    (`reading-undefined-14`_), refusing one the type's own size and
    signedness can't hold with ``OutOfRange``. Encoding takes the integer
    back through the calibrator, as ``--resolve-open calibrator-inverse``
    says of a telemetry type (`reading-undefined-158`_) and
    ``--resolve-open command-calibrator`` of a command's
    (`reading-contradictory-57`_), and the float encoding holds the
    result. A constant's ``initialValue`` is compared as the value a
    packet holds for it, as any calibrated integer's is
    (`reading-undefined-176`_).
