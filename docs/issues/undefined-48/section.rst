.. _undefined 48:

Undefined 48: A computed value for an integer or enumeration
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The example "4 8 /, would result as 0.5" makes the arithmetic floating
point, but nothing says how a result reaches an output parameter of an
integer, enumerated, boolean or other type than a float: whether the
output takes its parameter's type, and if so how a double is rounded,
what a value the type doesn't hold is, and what number is true.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.6.4, "InputOutputAlgorithm",
  p. 11: an algorithm's outputs "are named ParameterRefs".
* XTCE 1.3 schema: the annotation of ``MathOperationCalibratorType``'s
  operand choice (lines 2849 and 2857) and of
  ``ArgumentMathOperationType``'s (lines 5277 and 5283): "the stack, 4 8 /,
  would result as 0.5"; ``TriggeredMathOperationType``'s
  ``outputParameterRef`` (line 2753), with no conversion stated;
  ``OutputParameterRefType`` (line 2721): its ``parameterName`` names "a
  parameter that will be updated by this algorithm".
  ``MathOperationType`` (line 5312), which the manual names, lacks the
  example.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same example, ``MathOperationCalibratorType`` (lines
  2706 and 2714); ``TriggeredMathOperationType``'s ``outputParameterRef``
  (line 2610).
* XTCE 1.1 specification: not addressed; Annex A.2, "Schema Text", p. 69:
  ``MathOperationType``'s ``ValueOperand`` is a ``double``.
* XTCE 1.1 schema: not addressed; ``MathOperationType`` (line 2714), its
  ``ValueOperand`` of type ``double`` (line 2719); ``MathAlgorithmType``'s
  ``outputParameterRef`` (line 1623).
* 660.1-G-2: not addressed; 5.11, "Defining Pseudo-Parameters", p. 5-30:
  "Pseudo-parameters are session parameters (variables) associated with
  an algorithm used to produce them"; p. 5-31 writes its example's result
  to a ``FloatParameterType``.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 48 in the manual
<tcs-xtce.html#reading-undefined-48>`__.

The schema settles that the output takes its parameter's type (lines
2721, 3398, 3498 and 3625): a double that isn't a value of that type
can't be one. How the double becomes one stays open.
