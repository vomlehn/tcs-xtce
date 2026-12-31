25. .. _reading-ambiguous-25:

    **What a float type's** ``sizeInBits`` **means** (`ambiguous 25`_).
    By default tcs-xtce refuses as unsupported a float parameter or
    argument type whose ``sizeInBits`` is narrower than what the type may
    have to hold, where the readings differ (``--resolve-open
    float-type-size:reject``): narrower than a float encoding, such as 32
    with a 64-bit encoding; with an integer encoding, and no calibrator,
    whose largest magnitude is beyond the integers the float holds
    exactly, 2 to the 24th for 32 bits and the 53rd for 64, so that a
    25-bit two's complement or 28-bit packed BCD encoding passes for 32;
    or below 64 with a calibrator, or for a number held as text, either
    of which can give a value beyond any narrower float. A type that
    leaves the size out has its default, 32, as though written (the
    user, 2026-12-23), so that a float type with a 64-bit encoding and no
    ``sizeInBits`` is refused; one with no encoding at all, such as a
    local parameter's, is never refused, as the size changes nothing
    there that the other readings would take otherwise (the user,
    2026-12-23).

    ``float-type-size:encoding-size`` takes the size as the schema's
    hint: the encoding or the calibration decides, and the value is a
    double, as tcs-xtce 0 read it; ``float-type-size:tcsxtce-0`` and
    ``all:tcsxtce-0`` give it too. ``float-type-size:type-size`` takes the
    size, written or left to its default, as real, as the Element
    Description does: with 32, a
    value decoded or encoded is rounded to the nearest 32-bit IEEE 754
    value, ties to even, and a finite one beyond that format's range is
    refused with ``OutOfRange``, decoding and encoding, in the generated
    Rust, C and Python and in the run-time codec. Its valid ranges are
    checked on the rounded value, and a raw value set as it is isn't
    rounded. With 64 or 128 the value is a double, as tcs-xtce holds
    every float.
