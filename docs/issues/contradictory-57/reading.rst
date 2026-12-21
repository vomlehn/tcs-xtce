57. .. _reading-contradictory-57:

    **Which way a command's calibrator runs** (`contradictory 57`_).
    tcs-xtce 0 followed the schema: a calibrator maps the raw value to the
    engineering value, for arguments too, and encoding inverts it (see
    Calibrators under `Supported XTCE`_); its ``CalibratorType`` converts
    "a source data type raw/uncalibrated value ... to an engineering
    unit/calibrated value" (XTCE 1.3 schema, line 2815). This is
    ``--resolve-open command-calibrator:invert``.
    ``command-calibrator:direct`` follows the Element Description, whose
    command calibrators "take values that are already in their proper
    units and convert them to an encoding for uplink" (660.1-G-2,
    4.4.2.1, p. 4-160): the calibrator is evaluated on the engineering
    value to give the raw value, and decoding inverts it. The issue, and
    each reading, covers the calibrators of a command's types: an
    argument type's, and a parameter type's in a ``CommandMetaData``'s
    ``ParameterTypeSet``, as the Element Description's text on command
    calibrators covers both. A ``TelemetryMetaData``'s parameter types
    are always read as the schema says, whatever packet uses them.

    The two give the same bits only for a calibrator that is its own
    inverse, on an argument held as an integer: a polynomial ``x``, or,
    on an integer argument, ``a - x``, each exponent's term given at most
    once; and a context calibrator whose every calibrator is one. Any
    other calibrator, a linear one included, gives other bits: under
    ``invert``, ``y = 1 + 2x`` sends 3 for 7, and under ``direct``, 15. On
    a float argument, ``a - x`` gives a zero of either sign, and on an
    argument held as a float, ``x`` may too. A time argument's calibrator
    is refused under ``direct`` (see `Known limitations`_).

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open command-calibrator:reject``); the
    reading of tcs-xtce 0 is ``command-calibrator:invert``, which
    ``command-calibrator:tcsxtce-0`` and ``all:tcsxtce-0`` give too.
