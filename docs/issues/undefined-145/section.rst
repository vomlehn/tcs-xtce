.. _undefined 145:

Undefined 145: Taking a value back through a ``MathOperationCalibrator``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A calibrator maps a raw value to an engineering value. A tool that
encodes a telemetry packet, such as a simulator or a test tool, starts
from the engineering value and needs the raw value, so it must take the
value back through the calibrator; so must a tool that decodes a command
whose calibrator runs from the engineering value to the raw value, as
the Element Description reads a command's (`contradictory 57`_). A
``MathOperationCalibrator`` is a postfix expression of any of its
operators, some of which, such as ``abs``, ``%`` and the rounding
operators, map many values to one, and its operands may be other
parameters' values. Nothing says how such an expression is taken back:
whether a tool solves it for the raw value, numerically or otherwise,
which raw value it gives where several give the engineering value, or
whether it may refuse; the specification and the Element Description
describe the calibrator only in the direction it is written.

Contradictory 57 covers the direction a command's calibrator runs, not
how one is taken back, so this issue holds under each of its readings,
and for every telemetry parameter type.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``CalibratorType`` (line 2813), which maps a raw
  value to an engineering value only; ``MathOperationCalibratorType``
  (line 2849), which describes the expression only as it is evaluated.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``CalibratorType`` (line 2670) and
  ``MathOperationCalibratorType`` (line 2706).
* XTCE 1.1 specification and schema: not addressed.
* 660.1-G-2: 4.3.2.2.6.4, "MathOperationCalibrator", p. 4-44, which
  describes it only as a calibration.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 145 in the manual
<tcs-xtce.html#reading-undefined-145>`__.
