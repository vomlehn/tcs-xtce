.. _incomplete 11:

Incomplete 11: Showing a value as text by its ``NumberFormat``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An integer or float type's ``ToString`` gives a ``NumberFormat`` that
says how its value is shown as text: the number base, the least and most
digits of the integer part and of the fraction, prefixes and suffixes for
negative and positive values, thousands grouping and notation. Each
attribute is described, with a default, but two cases that every
implementation reaches are not:

* A value with more fraction digits than ``maximumFractionDigits``
  allows. The digits beyond have to be dropped, and nothing says how:
  rounded to the nearest, with ties to even or upwards, or cut off. The
  readings differ wherever such a value is shown, by one in the last
  digit kept: 2.5 with no fraction digits is 2 rounded half to even, 3
  rounded half up and 2 cut off.
* A negative value in a ``numberBase`` of ``Hexadecimal``, ``Octal`` or
  ``Binary``. The negative prefix and suffix are described for every
  base, so the value's magnitude may be shown between them, as in base
  10; but a negative value in those bases is commonly shown as its two's
  complement, at the size of the value's encoding. -1 in an 8-bit
  integer is ``-1`` the first way and ``FF`` the second.

The 1.1 schema calls the ``NumberFormat`` "Java style" (line 2767), which
points at Java's ``DecimalFormat`` without making it normative; that
class rounds half to even by default and has no number base.

Further points of ``NumberFormat`` that XTCE leaves open are issues of
their own: `undefined 124`_ (its characters), `undefined 125`_ (its
notations), `undefined 126`_ (zero's prefix and suffix), `ambiguous
103`_ (a fraction with no ``maximumFractionDigits``), `incomplete 13`_
(more integer digits than ``maximumIntegerDigits``), `incomplete 14`_ (a
``minimumIntegerDigits`` of 0), and, under a reading of this one,
`incomplete 15`_ and `incomplete 16`_ (a two's complement's prefixes and
size).

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.1, "ParameterTypeSet",
  p. 6, names "string conversion 'ToString' specifications" only.
* XTCE 1.3 schema: ``ToStringType`` (line 4427); ``NumberFormatType``
  (line 5389), its ``maximumFractionDigits`` (line 5403), which says
  only that, absent, "all requires digits are used to fully characterize
  the value", and its ``negativeSuffix`` and ``negativePrefix`` (lines
  5418 and 5428), described alike for every base; ``RadixType`` (line
  5510).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same: ``ToStringType`` (line 4158),
  ``NumberFormatType`` (line 5034), ``maximumFractionDigits`` (line
  5048), ``RadixType`` (line 5155).
* XTCE 1.1 specification: not addressed; Annex A reprints the schema.
* XTCE 1.1 schema: the ``NumberFormat`` element of ``ToString`` (line
  2784), its attributes without annotation, the ``ToString`` described
  as "a Java style NumberFormat" (line 2767).
* 660.1-G-2: 4.3.2.4.4.6, "ToString Element", p. 4-86, which says only
  that it is used to print an integer; the inheritance table in
  4.3.2.2.3.3,
  p. 4-19, says a derived type's ``ToString`` overrides its base's.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `incomplete 11 in the manual
<tcs-xtce.html#reading-incomplete-11>`__.
