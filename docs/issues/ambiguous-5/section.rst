.. _ambiguous 5:

Ambiguous 5: ``ThisParameterOperand`` in a calibrator
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

In a ``MathOperationCalibrator``, ``ThisParameterOperand`` is "the
calibrator's value only. If the raw value is needed, specify it explicitly
using ParameterInstanceRefOperand." A calibrator computes the calibrated
value from the raw one, so reading "the calibrator's value" as the
calibrated value is circular, and the raw value, the calibrator's input,
is said to need another operand. In XTCE 1.3 the same operand in a
``ParameterToSet``'s ``Derivation`` is "the calibrated/engineering value
only"; algorithms (``MathOperationType``) inherit the calibrator's wording.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``MathOperationCalibratorType`` (line 2849), its
  ``ThisParameterOperand`` (line 2864), annotation (line 2866): "It is the
  calibrator's value only.  If the raw value is needed, specify it
  explicitly using ParameterInstanceRefOperand."; ``MathOperationType``
  (line 5312) extends it; ``ArgumentMathOperationType`` (line 5277), used
  by ``ParameterToSetType``'s ``Derivation`` (line 2261), its
  ``ThisParameterOperand`` (line 5290), annotation (line 5292): "It is the
  calibrated/engineering value only."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``MathOperationCalibratorType`` (lines 2706, 2721 and
  2723), as XTCE 1.3; ``MathOperationType`` (line 4981) extends it; there
  is no ``ArgumentMathOperationType``.
* XTCE 1.1 specification: not addressed; A.2, "Schema Text", p. 69,
  reprints the 1.1 schema's annotation.
* XTCE 1.1 schema: ``MathOperationCalibrator`` (line 1598) is a
  ``MathOperationType`` (line 2714), whose ``ThisParameterOperand`` (lines
  2724 and 2726) is "Use the value of this parameter in the calculation",
  without saying raw or calibrated.
* 660.1-G-2: not addressed; 4.3.2.2.6.4, "MathOperationCalibrator", p.
  4-44, and 4.3.7.3, "MathAlgorithm Element", p. 4-158, don't mention the
  operand.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 5 in the manual
<tcs-xtce.html#reading-ambiguous-5>`__.

Differences between XTCE versions that bear on it: `1112-071
<xtce-version-differences.html#v1112-071>`__, `1112-072
<xtce-version-differences.html#v1112-072>`__, `1213-105
<xtce-version-differences.html#v1213-105>`__.
