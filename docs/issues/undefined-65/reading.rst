65. .. _reading-undefined-65:

    **A type with another kind's data encoding** (`undefined 65`_).
    tcs-xtce refuses as unsupported each pair of type and data encoding that
    the schema allows and nothing says how the value converts to and from:
    an integer type with a ``FloatDataEncoding`` or a
    ``BinaryDataEncoding``; a float type with a ``BinaryDataEncoding``; an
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
