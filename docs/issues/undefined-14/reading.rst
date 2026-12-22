14. .. _reading-undefined-14:

    **Rounding to an integer** (`undefined 14`_). tcs-xtce (see "Rounding to
    an integer" under `Supported XTCE`_): through a calibrator, half up, as
    Java's ``Math.round``; without one, truncated, as a Java cast to
    ``long``. Under every reading, a value that rounds below 0 for an
    unsigned integer, decoded or encoded, is refused with ``OutOfRange``;
    in that refusal ``half-up`` departs from Yamcs. ``--resolve-open
    calibrated-rounding:half-away`` rounds every one half away from zero;
    ``calibrated-rounding:half-even`` half to even, IEEE 754's default
    rounding, roundTiesToEven (IEEE 754-2019, 4.3.3); and
    ``calibrated-rounding:toward-zero`` towards zero, as C converts a float
    to an integer (ISO C, 6.3.1.4). The readings differ for every value that
    isn't whole: 2.5 is 3 under ``half-away``, and under ``half-up`` through
    a calibrator, and 2 under ``half-even`` and ``toward-zero``, and under
    ``half-up`` without a calibrator.

    By default tcs-xtce refuses as unsupported every type that may have to
    make a value that isn't whole into an integer (``--resolve-open
    calibrated-rounding:reject``): an integer type with a calibrator,
    whose calibrated value decoding rounds and whose raw value encoding
    rounds through the inverse; a float type held in an integer encoding,
    with a calibrator or without one, whose raw value encoding rounds; a
    time type held in an integer encoding, whose value, seconds, need not
    be whole, and which encoding rounds to the count its units,
    ``scale``, ``offset`` or calibrator give, or to whole seconds without
    them; and an algorithm's integer or enumerated output under
    ``--resolve-open algorithm-output:typed``. The reading of tcs-xtce 0 is
    ``calibrated-rounding:half-up``, which ``calibrated-rounding:tcsxtce-0``
    and ``all:tcsxtce-0`` give too.
