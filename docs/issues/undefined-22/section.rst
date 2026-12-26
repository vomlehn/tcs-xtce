.. _undefined 22:

Undefined 22: The precision of calibration
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Nothing says at what precision a calibrator's arithmetic is done, which
decides the low digits of a value wider than a double holds exactly. A
type's ``sizeInBits`` is only a hint at the precision needed to store the
value, and polynomial coefficients are ``double``.

Locations:

* XTCE 1.3 specification: 6.1.2.1, "ParameterTypeSet", p. 8: the
  ParameterType's ``sizeInBits`` "provide hints on the precision required
  to store the data"; nothing on calculation.
* XTCE 1.3 schema: not addressed; ``TermType``'s ``coefficient`` (line
  5615) is ``double``.
* XTCE 1.2 specification: 6.1.2.1, "ParameterTypeSet", p. 8: the same
  words.
* XTCE 1.2 schema: not addressed; ``TermType``'s ``coefficient`` (line
  5260) is ``double``.
* XTCE 1.1 specification: not addressed; Annex A, p. 72, ``coefficient``
  of type ``double``.
* XTCE 1.1 schema: not addressed; ``PolynomialType``'s ``Term``
  ``coefficient`` (line 2881) is ``double``.
* 660.1-G-2: not addressed. 4.3.2.4.4.3, "sizeInBits Attribute", p. 4-86:
  an integer type's ``sizeInBits`` "should match or exceed the precision
  needed to capture the DataEncoding"; 4.3.2.4.6.3, "sizeInBits
  Attribute", p. 4-95: a float type's ``sizeInBits`` "is used to describe
  the precision of the output of a calibrator".
* 660.0-B-2: as XTCE 1.2, p. 18; and through Annex A, the XTCE 1.2
  schema.

tcs-xtce's reading: `undefined 22 in the manual
<tcs-xtce.html#reading-undefined-22>`__.
