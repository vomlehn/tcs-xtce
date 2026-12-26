* - ``calibrated-self``
  - ``reject``
  - A ``MathOperationCalibrator`` whose ``ParameterInstanceRefOperand``
    names the calibrated value of the parameter it calibrates is
    rejected (`ambiguous 23`_).
* -
  - ``circular``
  - It is refused as a loop: the operand is the value the calibrator
    computes, which would then depend on itself. Source: the XTCE 1.3
    schema, ``ParameterInstanceRefType`` (line 1035).
