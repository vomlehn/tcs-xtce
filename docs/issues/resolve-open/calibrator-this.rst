* - ``calibrator-this``
  - ``reject``
  - A ``MathOperationCalibrator`` that uses a ``ThisParameterOperand``
    is refused as unsupported (`ambiguous 5`_).
* -
  - ``raw``
  - The operand is the raw value, the calibrator's input, the only
    reasonable reading: the calibrated value would be circular, as the
    calibrator computes it. It was the default before 1.0;
    ``tcsxtce-0`` takes it. Source: tcs-xtce's own, as the schema's
    "the calibrator's value only" names neither value.
