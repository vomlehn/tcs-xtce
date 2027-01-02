* - ``calibrated-self``
  - ``reject``
  - A ``MathOperationCalibrator`` whose ``ParameterInstanceRefOperand``
    names the calibrated value of the parameter it calibrates, or which
    has a ``ThisParameterOperand``, is rejected (`ambiguous 23`_,
    `ambiguous 5`_). The message shows the operand that names the raw
    value being calibrated, for a document that meant it, and, for a
    ``ThisParameterOperand``, ``--match-implementation
    calibrator-this:yamcs``, which reads it as that raw value.
* -
  - ``circular``
  - It is refused as a loop: the operand is the value the calibrator
    computes, which would then depend on itself. Source: the XTCE 1.3
    schema, ``ParameterInstanceRefType`` (line 1035), and, for
    ``ThisParameterOperand``, ``MathOperationCalibratorType`` (line
    2866).
