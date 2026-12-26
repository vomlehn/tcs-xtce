.. _undefined 47:

Undefined 47: Undefined operations
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The math operators' annotations name conditions, such as division by 0, as
undefined, and say to use bitwise operators only on unsigned operands,
without saying what follows when that happens.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``MathOperatorsType`` (line 4973): the appinfo of ``/``
  (lines 4993 and 4996): "An undefined condition exists if x2 is 0", and
  the like for ``%``, ``^`` and other operators (lines 5002 to 5105); the
  appinfo of ``<<`` (lines 5133 and 5136) and the other bitwise operators:
  "Use bitwise operators only on unsigned operands".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``MathOperatorsType`` (line 4677; ``/``, lines
  4697 and 4700; ``<<``, lines 4837 and 4840).
* XTCE 1.1 specification: not addressed; Annex A.2, "Schema Text", p. 68:
  ``MathOperatorsType``, "Mathematical operators", without per-operator
  annotations.
* XTCE 1.1 schema: not addressed; ``MathOperatorsType`` (line 2650).
* 660.1-G-2: not addressed; 4.3.7.3, "MathAlgorithm Element", p. 4-158:
  "The various available operands and operations are documented in the
  annotation of the element."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 47 in the manual
<tcs-xtce.html#reading-undefined-47>`__.
