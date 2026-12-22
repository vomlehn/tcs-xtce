.. _undefined 99:

Undefined 99: A number too large for a double
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Many of XTCE's numbers are ``xs:double``\ s: attributes such as a
polynomial's coefficients, a float type's ``initialValue`` and its
ranges, and, as strings in that form, a comparison's ``value`` for a
float and, in XTCE 1.1, a ``ValueOperand``. XML Schema 1.0's lexical
form of a double allows any number of digits and any exponent, so that
``1E400`` is in that form, while the largest finite double is about
1.8E308. XML Schema 1.0 maps a literal to the nearest double without
saying whether a number past the largest finite one is the largest
finite double, an infinity, or no value at all. XML Schema 1.1, which
XTCE doesn't use, maps it to the infinity of its sign, as IEEE 754's
overflow does when rounding to nearest. XTCE doesn't say which version's
mapping applies to its values. ``INF``, ``-INF`` and ``NaN``, written
so, are the same under every reading, and a number too small rounds to
zero under all of them.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: attributes of type ``double``, such as ``TermType``'s
  ``coefficient`` (line 5615), ``FloatDataType``'s ``initialValue``
  (line 3579) and ``FloatRangeType``'s ``minInclusive`` (line 6111);
  ``ComparisonType``'s ``value`` (lines 4695 and 4697), whose annotation
  gives a float's value as "float=xs:double".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same: ``TermType``'s ``coefficient`` (line
  5260), ``FloatDataType``'s ``initialValue`` (line 3426),
  ``FloatRangeType``'s ``minInclusive`` (line 5693), and
  ``ComparisonType``'s ``value`` (lines 4421 and 4423).
* XTCE 1.1 specification: not addressed; Annex A reprints the schema.
* XTCE 1.1 schema: ``PolynomialType``'s ``coefficient`` (line 2881),
  ``FloatDataType``'s ``initialValue`` (line 2048), ``FloatRangeType``'s
  ``minInclusive`` (line 3052), and ``MathOperationType``'s
  ``ValueOperand`` (line 2719), each of type ``double``.
* 660.1-G-2: not addressed.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.
* XML Schema 1.0 Part 2: 3.2.5, "double": its lexical form, and its
  mapping of a literal to the nearest double, with nothing on a literal
  past the largest.
* XML Schema 1.1 Part 2: 3.3.5, "double", and its lexical mapping, which
  takes a literal too large in magnitude to the infinity of its sign.
* IEEE 754-2019: 7.4, "Overflow": rounding to nearest, a result too
  large in magnitude is the infinity of its sign.

tcs-xtce's reading: `undefined 99 in the manual
<tcs-xtce.html#reading-undefined-99>`__.
