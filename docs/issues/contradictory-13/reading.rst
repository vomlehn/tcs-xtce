13. .. _reading-contradictory-13:

    **A context with no calibrator** (`contradictory 13`_). tcs-xtce
    follows the schema, which requires the context's ``Calibrator``.
    Where an encoding has no ``DefaultCalibrator`` and no context
    matches, see `reading-undefined-94`_.

    Why no option: no valid document can give a context calibrator without its
    ``Calibrator`` (XTCE 1.3 schema, line 4709), so none can rely on an empty
    change for a calibrator; the alarm side is `contradictory 82`_'s.
