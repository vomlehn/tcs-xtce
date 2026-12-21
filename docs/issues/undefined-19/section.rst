.. _undefined 19:

Undefined 19: Numbers and times held as text
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema lets an integer, float or time type have a
``StringDataEncoding``, but nothing says how the text reads: its base,
sign, decimal point, exponent or, for a time, its form.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``BaseDataType``'s ``StringDataEncoding`` (lines 3231
  and 3233) and the time ``EncodingType``'s (lines 4018 and 4020):
  "String encoding is a common encoding where the raw binary is in a form
  that gets interpreted as a character sequence", nothing about the form.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotation: ``BaseDataType``'s
  ``StringDataEncoding`` (lines 3078 and 3080), ``EncodingType``'s (lines
  3782 and 3784).
* XTCE 1.1 specification: not addressed; Annex A, pp. 56 and 57, the same
  choice of encodings, without annotations.
* XTCE 1.1 schema: ``BaseDataType``'s ``StringDataEncoding`` (line 1937)
  and ``BaseTimeDataType``'s (line 1966), without annotations.
* 660.1-G-2: 4.3.2.4.4.5, "IntegerDataEncoding Element", p. 4-86:
  "StringDataEncoding and FloatDataEncoding are undefined for
  IntegerParameterType, and their use would be user dependent";
  4.3.2.4.8.4, "DataEncoding Elements", p. 4-102, of times: "The other
  encodings are not defined"; yet Table 4-12, "Settings for Uncalibrated
  Relative and AbsoluteParameterTypes" (4.3.2.5.2, p. 4-114), gives their
  encodings as "Integer and String likely".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 19 in the manual
<tcs-xtce.html#reading-undefined-19>`__.
