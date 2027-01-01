23. .. _reading-ambiguous-23:

    **A calibrator's operand naming the calibrated value of its own
    parameter** (`ambiguous 23`_). By default tcs-xtce refuses a
    ``MathOperationCalibrator`` whose ``ParameterInstanceRefOperand``
    names the calibrated value of the parameter it calibrates
    (``useCalibratedValue`` true, its default) as unsupported
    (``--resolve-open calibrated-self:reject``).
    ``calibrated-self:circular`` reads it as the value the calibrator is
    computing, the schema's "current value" of instance 0 (XTCE 1.3
    schema, ``ParameterInstanceRefType``, line 1035), and refuses it as
    a loop, naming the calibrator's type and the parameter. The value the
    calibrator computed for the parameter's previous instance, as the
    operand's "last received/assigned value"
    (``MathOperationCalibratorType``, line 2876) can be read, is a
    reasonable reading too, but isn't built yet: what the parameter's
    first instance reads, with no earlier value, is open (`undefined
    129`_), and none of the ``no-value-yet`` points covers a calibrator's
    operand. With ``useCalibratedValue="false"`` the operand names the
    raw value, the value being calibrated, and this point doesn't arise.

    A ``ThisParameterOperand`` in a ``MathOperationCalibrator``, which
    the schema calls "the calibrator's value only" (line 2866), is read
    by this point too, as `reading-ambiguous-5`_ says.
