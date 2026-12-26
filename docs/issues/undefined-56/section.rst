.. _undefined 56:

Undefined 56: An operand that isn't a number
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The math operators are defined on numbers, and a ``MathOperation`` pushes
"either fixed values or ParameterInstances" as operands, but a parameter
may be of any type, and nothing says what number an enumeration, a
boolean, a time, a string, binary data, an array or an aggregate is. An
absolute time is a point in time, whose number depends on the epoch it is
counted from, and types may have different epochs, or none. A
``ValueOperand`` is a string in the 1.2 and 1.3 schemas, where 1.1 made it
a ``double``, and nothing says which strings are numbers.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``MathOperatorsType`` (line 4973), its annotation (line
  4975), each operator's annotation giving numbers, such as "addition (x1
  x2 -- x1+x2)"; ``MathOperationType`` (line 5312) and
  ``MathOperationCalibratorType`` (line 2849), their annotations (lines
  5283 and 2857): "operands (either fixed values or ParameterInstances)";
  ``ValueOperand`` (lines 2859 and 5285), ``type="string"``;
  ``ParameterInstanceRefOperand`` (lines 2874 and 5300) and
  ``ArgumentInstanceRefOperand`` (line 5305), references to a parameter or
  argument of any type.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``MathOperatorsType`` (line 4677),
  ``MathOperationCalibratorType`` (line 2706), its ``ValueOperand`` (line
  2716), ``type="string"``, and ``ParameterInstanceRefOperand`` (line
  2731); ``MathOperationType`` (line 4981) extends it.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``MathOperationType`` (line 2714), its annotation (line
  2716): "operands (either fixed values or ParameterInstances)"; its
  ``ValueOperand`` (line 2719) is a ``double``, and its
  ``ParameterInstanceRefOperand`` (line 2729) a reference to a parameter
  of any type.
* 660.1-G-2: not addressed; 4.3.2.2.6.4, "MathOperationCalibrator", p.
  4-44, and 4.3.7.3, "MathAlgorithm Element", p. 4-158: "The various
  available operands and operations are documented in the annotation of
  the element."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 56 in the manual
<tcs-xtce.html#reading-undefined-56>`__.
