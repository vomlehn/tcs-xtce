* - ``calibrator-this``
  - ``reject``
  - A ``MathOperationCalibrator`` that uses a ``ThisParameterOperand``
    is refused as unsupported (`ambiguous 5`_).
* -
  - ``raw``
  - The operand is the raw value, the calibrator's input: in a
    calibrator, the calibrated value would be circular, as the
    calibrator computes it. It was the default before 1.0;
    ``tcsxtce-0`` takes it. Source: tcs-xtce's own, as the schema's
    "the calibrator's value only" names neither value. In an XTCE 1.2
    ``ParameterToSet``'s ``Derivation`` the operand becomes the target
    parameter's raw value.
* -
  - ``calibrated``
  - The operand is the calibrated value. In a calibrator that is the
    value the calibrator computes, so a ``MathOperationCalibrator`` that
    uses the operand is refused as a loop. In an XTCE 1.2
    ``ParameterToSet``'s ``Derivation``, where 1.2 calls the operand the
    calibrator's value, it is the target parameter's calibrated value,
    as XTCE 1.3 says (`1213-105
    <xtce-version-differences.html#v1213-105>`__). Source: the XTCE 1.3
    schema, ``ArgumentMathOperationType``'s ``ThisParameterOperand``
    (line 5292), "the calibrated/engineering value only".
