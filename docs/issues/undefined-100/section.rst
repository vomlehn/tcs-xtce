.. _undefined 100:

Undefined 100: An algorithm's output as a raw or an engineering value
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A parameter whose type has a calibrator has two values: the raw value,
which its encoding holds, and the engineering value the calibrator makes
of it. An enumerated parameter has two as well: the raw value, an
integer, and the label that lists it. An algorithm's inputs say which
they take, by ``useCalibratedValue``. Its outputs say nothing of the
kind: nothing says whether the value an algorithm computes for an output
parameter is that parameter's raw value, which its calibrator then makes
the engineering value, or its engineering value itself. The two readings
give different values wherever the output parameter's type has a
calibrator, and, where the output is made a value of an enumerated type
(`undefined 48`_), give a label under the one and nothing under the
other, as no number is a label. Where the raw and engineering values
are the same, as for a type without a calibrator, they agree.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.6.4,
  "InputOutputAlgorithm", p. 11, says only that an algorithm's outputs
  are named parameter references.
* XTCE 1.3 schema: ``OutputParameterRefType`` (line 2719), which names
  the parameter an algorithm updates and has no attribute saying which
  of its values; ``TriggeredMathOperationType``'s ``outputParameterRef``
  (line 2753), likewise; against them, ``ParameterInstanceRefType``'s
  ``useCalibratedValue`` (line 1040), which an input
  (``InputParameterInstanceRefType``, line 2637) has; the
  ``DefaultCalibrator`` of ``IntegerDataEncodingType`` and
  ``FloatDataEncodingType`` (lines 4146 and 4053), whose annotations
  have a calibrator take the raw value to the engineering value; and
  ``ValueEnumerationType``'s ``value`` (line 5683), annotated as the raw
  value a label is associated with.
* XTCE 1.2 specification: not addressed; 6.1.2.6.4, p. 11, as in 1.3.
* XTCE 1.2 schema: the same: ``OutputParameterRefType`` (line 2576),
  ``TriggeredMathOperationType``'s ``outputParameterRef`` (line 2610),
  ``ParameterInstanceRefType``'s ``useCalibratedValue`` (line 1003),
  ``InputParameterInstanceRefType`` (line 2502), the
  ``DefaultCalibrator``\ s (lines 3910 and 3817), and
  ``ValueEnumerationType``'s ``value`` (line 5323).
* XTCE 1.1 specification: not addressed; 7.1.2.6.4,
  "InputOutputAlgorithm", p. 13, as in 1.3.
* XTCE 1.1 schema: ``InputOutputAlgorithmType``'s ``OutputParameterRef``
  (line 1532) and ``MathAlgorithmType``'s ``outputParameterRef`` (line
  1623), neither saying which value; ``ParameterInstanceRefType``'s
  ``useCalibratedValue`` (line 681); the ``DefaultCalibrator``\ s (lines
  2175 and 2210), without annotations; and ``ValueEnumerationType``'s
  ``value`` (line 2969), not said to be raw or engineering.
* 660.1-G-2: not addressed; 5.11, "Defining Pseudo-Parameters", pp.
  5-30 and 5-31, whose example writes an algorithm's result to a float
  parameter whose type has no encoding, and so no calibrator.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 100 in the manual
<tcs-xtce.html#reading-undefined-100>`__.
