35. .. _reading-contradictory-35:

    **Whether** ``ValidRange`` **applies to the raw or the calibrated
    value** (`contradictory 35`_). For a type with no calibrator the two
    are the same. For a calibrated type, under ``--resolve-open
    valid-range-domain:calibrated``, tcs-xtce 0's reading, tcs-xtce
    follows the schema, whose ``validRangeAppliesToCalibrated`` defaults
    to ``true``: a range applies to the calibrated value. A calibrated
    type whose range is marked ``validRangeAppliesToCalibrated="false"``,
    which this reading would never check, is refused as unsupported,
    naming ``valid-range-domain:raw``, the reading that checks it; under
    ``valid-range-domain:tcsxtce-0`` and ``all:tcsxtce-0`` such a range is
    not checked, as tcs-xtce 0 left it. Under
    ``valid-range-domain:raw`` it follows the Element Description's
    4.3.2.4.4.2 (p. 4-86), "ValidRange occurs on the raw values, before
    Calibration", and 4.3.2.4.6.2 (p. 4-94), where
    ``validRangeAppliesToCalibrated`` "is ignored since the ValidRange
    check is always applied before calibration", as its Figure 4-10
    (p. 4-17) draws it: a range applies to the raw value, whatever
    ``validRangeAppliesToCalibrated`` says. Decoding checks the raw value
    read, as ``--resolve-open valid-range`` says; encoding checks the
    raw value the inverted calibrator gives, rounded as an integer
    encoding rounds it, so that a value encoded decodes again, and
    refuses one outside with ``OutOfRange``. A size or count taken from
    such a type is then bounded by its encoding alone.

    By default tcs-xtce refuses as unsupported a type with both a
    calibrator and a ``ValidRange`` (or ``ValidRangeSet``), the case the
    readings differ on (``--resolve-open valid-range-domain:reject``);
    the reading of tcs-xtce 0 is ``valid-range-domain:calibrated``, which
    ``valid-range-domain:tcsxtce-0`` and ``all:tcsxtce-0`` give too.
