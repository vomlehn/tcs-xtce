16. .. _reading-incomplete-16:

    **The size of a two's complement without an integer encoding**
    (`incomplete 16`_). Under ``--resolve-open
    number-format-negative:twos-complement`` tcs-xtce refuses by default
    as unsupported a type whose values can be negative where it isn't an
    integer type held in an integer encoding without a calibrator: a
    calibrated type, a float type, or one held as text
    (``--resolve-open number-format-twos-size:reject``). Under
    ``type-size`` the two's complement is taken at the type's own
    ``sizeInBits``, so that -1 in a float type of 64 bits shown in
    hexadecimal is sixteen ``f``; a type that doesn't write one, itself
    or through its base type, is refused as unsupported, naming it, as
    its schema default isn't assumed. A value beyond that size is
    refused with ``OutOfRange``. The
    reading is tcs-xtce's own, applied alike in the generated Rust, C
    and Python and in the run-time codec.
