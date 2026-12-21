.. _contradictory 30:

Contradictory 30: The math operators
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Several annotations of ``MathOperatorsType`` disagree with their own stack
notation: ``!`` (logical not) and ``~`` (bitwise not) are written with two
operands, and ``~``'s result "can only be 0 or 1"; ``over`` says it
duplicates the top item, where its notation copies the second; ``div``
(Euclidean division) is written with one operand; and ``%`` gives "the
modulo", while asking implementations to "verify modulo versus remainder
behavior", leaving the sign of the result open.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``MathOperatorsType`` (line 4973): ``%`` (line 4999),
  "modulo (x1 x2 -- x3) Divide x1 by x2, giving the modulo x3" (line
  5001), and its ``appinfo`` (line 5002), "Implementations should verify
  modulo versus remainder behavior"; ``over`` (line 5128), "Duplicate top
  item on the stack (x1 x2 -- x1 x2 x1)" (line 5130); ``!`` (line 5169),
  "logical not (x1 x2 -- x1 ! x2)" (line 5171); ``div`` (line 5180),
  "Euclidean division quotient (x1 -- div(x1))" (line 5182); ``~`` (line
  5242), "Bitwise not operation (x1 x2 -- x1 ~ x2) The result of this can
  only be 0 or 1" (line 5244).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotations, ``MathOperatorsType`` (line
  4677): ``%`` (lines 4703, 4705 and 4706), ``over`` (lines 4832 and
  4834), ``!`` (lines 4873 and 4875), ``div`` (lines 4884 and 4886),
  ``~`` (lines 4946 and 4948).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: not addressed; ``MathOperatorsType`` (line 2650) has
  no ``!``, ``~``, ``over`` or ``div``, and its ``%`` (line 2659) has no
  annotation; the ``Operator`` element of ``MathOperationType`` (lines
  2734 and 2736) lists ``%`` among the "Binary operators", without saying
  modulo or remainder.
* 660.1-G-2: not addressed; 4.3.7.3, "MathAlgorithm Element", p. 4-158:
  "The various available operands and operations are documented in the
  annotation of the element."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 30 in the manual
<tcs-xtce.html#reading-contradictory-30>`__.

Differences between XTCE versions that bear on it: `1112-069
<xtce-version-differences.html#v1112-069>`__.
