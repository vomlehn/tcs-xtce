.. _contradictory 31:

Contradictory 31: What a math algorithm is
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The specification's text describes a math algorithm as one operation on
two operands; the schema gives a ``MathAlgorithm`` a whole postfix
expression, with any number of operands and operators.

Locations:

* XTCE 1.3 specification: 6.1.2.6.1, "MathAlgorithm", p. 11: "A Math
  Algorithm is a simple mathematical operation with two operands".
* XTCE 1.3 schema: ``MathAlgorithmType`` (line 2661), its annotation
  (line 2663): "Describe a postfix (Reverse Polish Notation (RPN))
  notation based mathmatical equations"; ``MathOperationType`` (lines
  5312 and 5314): "It uses a stack where operands ... are pushed onto the
  stack".
* XTCE 1.2 specification: the same, 6.1.2.6.1, "MathAlgorithm", p. 11.
* XTCE 1.2 schema: the same, ``MathAlgorithmType`` (lines 2518 and 2520)
  and ``MathOperationType`` (lines 4981 and 4983).
* XTCE 1.1 specification: the same, 7.1.2.6.1, "MathAlgorithm", p. 12.
* XTCE 1.1 schema: ``MathAlgorithmType`` (line 1609) agrees with the
  specification's text, "A simple mathematical operation" (line 1611),
  but its ``MathOperation`` is a ``MathOperationType`` (lines 2714 and
  2716), the same postfix expression as in 1.2 and 1.3.
* 660.1-G-2: 4.3.7.3, "MathAlgorithm Element", p. 4-158: "describes
  formulas using a postfix notation"; its example in 5.11, "Defining
  Pseudo-Parameters", p. 5-31, has three operators and four operands.
* 660.0-B-2: as XTCE 1.2, p. 21.

tcs-xtce's reading: `contradictory 31 in the manual
<tcs-xtce.html#reading-contradictory-31>`__.

Why no option: the schema's structure allows any number of operations (XTCE 1.3
schema, ``MathOperationType``, lines 5312 and 5314), as the Element
Description's example shows (5.11, p. 5-31), and the specification's sentence
(6.1.2.6.1, p. 11) is garbled on its own terms, ending with an operand where an
operator is meant; no document is read differently by the two, only accepted or
not.
