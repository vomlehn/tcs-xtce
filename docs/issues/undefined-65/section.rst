.. _undefined 65:

Undefined 65: A type with another kind's data encoding
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

``BaseDataType`` lets every type of a value -- integer, float,
enumeration, boolean, string and binary -- take any of the four data
encodings, but nothing says how a value converts to and from most of the
pairs that aren't its own kind: an integer held as a float without a
calibrator (the Element Description gives one with a calibrator the
calibrator to convert it), or held as binary data, a float held as
binary data, an enumeration held as a float, a
string or binary data, a boolean held as a float or binary data, a string
held as an integer or a float, and binary data held as an integer, a
float or a string. Only the binary encoding is described as a "pass
through" whose "custom transformation capability is available if
needed", without saying what the value is with none. (A number held as
text is `undefined 19`_; a calibrator on an enumeration or boolean is
`undefined 16`_.)

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``BaseDataType`` (line 3203): "The encoding elements
  are optional because they describe the raw wire encoded form of the
  data type"; its choice (line 3215) of ``BinaryDataEncoding`` (lines
  3216 and 3218): "a "pass through" raw encoding form where one of the
  more common encodings is not required for the parameter. A custom
  transformation capability is available if needed.",
  ``FloatDataEncoding`` (lines 3221 and 3223), ``IntegerDataEncoding``
  (lines 3226 and 3228) and ``StringDataEncoding`` (lines 3231 and 3233),
  each "a common encoding where the raw binary is in a form that gets
  interpreted as" its own kind of value; ``ArgumentBaseDataType`` (line
  3247), the same for arguments.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``BaseDataType`` (line 3050) and
  ``ArgumentBaseDataType`` (line 3094), the same choice and annotations.
* XTCE 1.1 specification: not addressed; Annex A, pp. 56 and 57, the same
  choice of encodings, without annotations.
* XTCE 1.1 schema: ``BaseDataType`` (line 1919), its choice (line 1933),
  the same four encodings, without annotations.
* 660.1-G-2: 4.3.2.4.4.5, "IntegerDataEncoding Element", p. 4-86:
  "BinaryDataEncoding is also an option. StringDataEncoding and
  FloatDataEncoding are undefined for IntegerParameterType, and their use
  would be user dependent"; 4.3.2.2.6.1, p. 4-39: the calibrators of a
  ``FloatDataEncoding`` and an ``IntegerDataEncoding`` "are used for
  FloatParameterType and IntegerParameterType", which gives an integer
  type held as a float a calibrator to convert it, though not what it is
  without one; 4.3.2.4.2.7.1, "General" (of
  "StringDataEncoding Element"), p. 4-69: "If the StringDataEncoding
  element cannot describe the string encoding properly,
  BinaryDataEncoding can be used. FloatDataEncoding and
  IntegerDataEncoding are not explicitly defined for
  StringParameterType". It gives a ``BinaryDataEncoding`` to a type of
  another kind whose format the other encodings can't describe:
  4.3.2.2.5.8.1, "General" (of "BinaryDataEncoding Element"), pp. 4-36
  and 4-37: it is for data that "is one of the other data types but
  cannot be described using the other data encodings (for example, a
  float format that is unavaible in FloatDataEncoding)"; 4.3.2.2.5.7.2,
  "encoding Attribute", p. 4-36, and 4.3.2.4.6.4, "BinaryDataEncoding
  and FloatDataEncoding Elements", p. 4-95: another float format uses a
  ``BinaryDataEncoding``, with the rest of its format in
  ``AncillaryData``; Table 4-13, "Settings for Alternative Uncalibrated
  ParameterTypes", p. 4-115: an integer, float or string type with a
  ``BinaryDataEncoding`` whose ``AncillaryData`` named
  ``INTEGER_FORMAT``, ``FLOAT_FORMAT`` or ``STRING_FORMAT`` "holds format
  name convention", without naming any convention; 4.3.2.4.5.3.3,
  "BinaryDataEncoding—FromBinaryTransformAlgorithm or
  ToBinaryTransformAlgorithm Elements", p. 4-90: the transform algorithms
  are "for transforming encoded binary data to the destination's data
  type". Nothing on the other pairs: an enumeration or a boolean held as
  a float, a string or binary data, a float held as a string, and binary
  data held as an integer, a float or a string.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 65 in the manual
<tcs-xtce.html#reading-undefined-65>`__.
