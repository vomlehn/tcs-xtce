57. .. _reading-contradictory-57:

    **Which way a command's calibrator runs** (`contradictory 57`_).
    tcs-xtce reads a command's calibrator, an argument type's or a
    parameter type's in a ``CommandMetaData``'s ``ParameterTypeSet``, as
    it reads telemetry's: it maps the raw value to the engineering value,
    and encoding inverts it (see Calibrators under `Supported XTCE`_),
    whatever ``--resolve-open calibrator-inverse`` says. A
    ``TelemetryMetaData``'s parameter types are read the same way,
    whatever packet uses them. ``--match-implementation
    command-calibrator:yamcs`` evaluates an argument type's calibrator on
    the engineering value to give the raw value instead, as Yamcs does
    (see `Matching other implementations: --match-implementation`_).

    Why no option: every normative text that says which way a calibrator
    runs says it runs from the raw value to the engineering value, with
    no exception for commands. The schema's ``CalibratorType`` converts
    "a source data type raw/uncalibrated value ... to an engineering
    unit/calibrated value" (XTCE 1.3 schema, line 2815), the
    ``DefaultCalibrator`` of the integer and float encodings, which
    argument types use too, is applied to the raw value "to arrive at the
    engineering/calibrated value" (lines 4055 and 4148), and argument
    types are named for their engineering type (line 1700). Only the
    Element Description reads a command's calibrator the other way, as
    taking values "already in their proper units" and converting them
    "to an encoding for uplink" (660.1-G-2, 4.4.2.1, p. 4-160), and it
    is informative: where it contradicts the normative text, the
    normative text is followed. The ``--resolve-open`` issue
    ``command-calibrator``, with its ``reject`` and ``direct``
    readings, is gone; tcs-xtce 0 read it the same way.

    The two readings give the same bits only for a calibrator that is its
    own inverse, on an argument held as an integer: a polynomial ``x``,
    or, on an integer argument, ``a - x``. Any other calibrator, a linear
    one included, gives other bits: ``y = 1 + 2x`` sends 3 for 7, and
    Yamcs 15.
