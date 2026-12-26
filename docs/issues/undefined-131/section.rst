.. _undefined 131:

Undefined 131: A ``MathOperation`` that leaves more than one value
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``MathOperation`` is postfix: its operands are pushed on a stack in
document order, and each operator pops its operands and pushes its
result. Nothing says what an operation that ends with more than one
value on the stack gives: it may be wrong, or the value on top may be
its result, the others left over. (One whose operator finds too few
operands, or that ends with none, has no result at all.)

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``MathOperationType`` (lines 5312 and 5314): operands
  "are pushed onto the stack from first to last", and operators pop
  them and push "the result back onto the stack"; nothing on what is
  left at the end.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, lines 4981 and 4983.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: the same, lines 2714 and 2716.
* 660.1-G-2: 4.3.7.3, "MathAlgorithm Element", p. 4-158: postfix
  notation, its operators "documented in the annotation"; nothing on
  what is left.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 131 in the manual
<tcs-xtce.html#reading-undefined-131>`__.
