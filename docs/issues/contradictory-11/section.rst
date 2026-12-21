.. _contradictory 11:

Contradictory 11: A value too large for what it is compared with
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

One annotation says a comparison's value is truncated to the bits of the
parameter it is compared with; others, in the same type and in the
condition's ``Value``, say a value outside the type's range is invalid.
A value such as ``300`` against an 8-bit parameter may be cut to ``44``
or refused.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ComparisonType`` (line 4684), its annotation (line
  4686): "The value is truncated to use the least significant bits that
  match the bit size of the Parameter being compared to"; its ``value``
  attribute (line 4697): "Supplied value must be within the ValidRange
  specified for the type"; ``ComparisonCheckType``'s ``Value`` (line
  4651): "Values must not exceed the characteristics for the data type or
  this is a validation error".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same three annotations, ``ComparisonType`` (lines
  4410 and 4412), its ``value`` (line 4423) and ``ComparisonCheckType``'s
  ``Value`` (line 4377).
* XTCE 1.1 specification: not addressed in its text; A.2 "Schema Text",
  p. 63, reprints the truncation annotation.
* XTCE 1.1 schema: only the truncation, ``ComparisonType`` (lines 2397
  and 2399); no annotation limits the value.
* 660.1-G-2: 9.3.2.5, "MetaCommand", p. 9-7, and Annex A, p. A-3, compare
  ``parameterRef="ID" value="256"``, where ``IDType`` (9.2.1.3, p. 9-2;
  Annex A, p. A-1) is an 8-bit unsigned integer; 3.4.3.2.6, "value
  Attribute", p. 3-8, says only that "the string may need to be converted to
  a different data type".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 11 in the manual
<tcs-xtce.html#reading-contradictory-11>`__.
