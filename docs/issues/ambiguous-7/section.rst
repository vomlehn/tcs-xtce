.. _ambiguous 7:

Ambiguous 7: An array's ``StartingIndex``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

"For partial entries of an array, the starting and ending index for each
dimension, OR the Size must be specified. Indexes are zero based."
(``DimensionType``). There is no ``Size`` element. Since XTCE 1.2 an
array type's own dimensions use the same ``DimensionType``, so they may
start at an index other than 0: the array could then be ``EndingIndex`` +
1 long with its first elements absent, or ``EndingIndex`` -
``StartingIndex`` + 1 long, indexed from ``StartingIndex``.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``DimensionType`` (line 3421), its annotation (line
  3423): "OR the Size must be specified.  Indexes are zero based.";
  ``StartingIndex`` (line 3426), "zero based index" (line 3428);
  ``EndingIndex`` (line 3431); the same in ``ArgumentDimensionType`` (lines
  3434 to 3444); used by ``ArrayParameterType``'s ``DimensionList`` (line
  890). No ``Size`` element exists.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``DimensionType`` (lines 3268, 3270, 3273,
  3275 and 3278), ``ArrayParameterType``'s ``DimensionList`` (line 853).
* XTCE 1.1 specification: not addressed; A.2, "Schema Text", p. 30,
  reprints the 1.1 schema's annotation.
* XTCE 1.1 schema: the same annotation on ``ArrayParameterRefEntryType``'s
  ``Dimension`` (lines 550 and 552), with an appinfo (line 553): "For an
  ArrayParameterType of size N, their should be N Dimensions";
  ``StartingIndex`` (lines 558 and 560). Dimensions are given only where
  the array is used, not in its type.
* 660.1-G-2: 4.3.2.4.10.3, "DimensionList Element", p. 4-107: an entry's
  list "may only be used to subset the DimensionList specified here in the
  ParameterType"; 4.3.4.8.9.1, "General", p. 4-146: "the dimension from
  zero to three (four items)"; 4.3.2.5.4.1, "ArrayParameterType", p. 4-120:
  an array from 0. None starts elsewhere.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 7 in the manual
<tcs-xtce.html#reading-ambiguous-7>`__.
