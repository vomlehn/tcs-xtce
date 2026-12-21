* - ``context-no-match``
  - ``reject``
  - An encoding with context calibrators and no ``DefaultCalibrator``
    is refused as unsupported, unless its contexts always match: one
    compares a value that is never absent with a constant by ``==``,
    another with the same constant by ``!=`` (`undefined 94`_).
* -
  - ``raw``
  - Where no context matches, the engineering value is the raw value,
    as for a type with no calibrator. It was the default before 1.0;
    ``tcsxtce-0`` takes it. Source: tcs-xtce's own.
* -
  - ``runtime-error``
  - Where no context matches, decoding and encoding refuse the value
    with ``Calibration``. Source: tcs-xtce's own.
