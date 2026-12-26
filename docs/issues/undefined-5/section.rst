.. _undefined 5:

Undefined 5: Binary values that aren't whole bytes
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

XTCE allows a binary encoding of any ``SizeInBits``, and its initial
values are ``hexBinary``, whole bytes whose "Extra bits are truncated from
the MSB (leftmost)". Nothing says how the bits of a binary value that
isn't whole bytes map to bytes when it is decoded or encoded, nor so what
a string type held as such binary data holds, its text being whole
bytes.

Locations:

* XTCE 1.3 specification: 6.1.2.1, "ParameterTypeSet", p. 7:
  "BinaryDataEncoding: specifies the bit order, the size in bits".
* XTCE 1.3 schema: ``BinaryDataEncodingType``'s ``SizeInBits`` (lines
  3863 and 3865): "Number of bits this value occupies on the stream being
  encoded/decoded"; ``BinaryDataType``'s ``initialValue`` (lines 3363 and
  3365): "Extra bits are truncated from the MSB (leftmost)".
* XTCE 1.2 specification: 6.1.2.1, "ParameterTypeSet", p. 7: the same
  words.
* XTCE 1.2 schema: ``BinaryDataEncodingType``'s ``SizeInBits`` (lines
  3702 and 3704) and ``BinaryDataType``'s ``initialValue`` (lines 3210 and
  3212), the same annotations.
* XTCE 1.1 specification: 7.1.2.1, "ParameterTypeSet", p. 9; Annex A,
  p. 57, ``BinaryDataType``'s ``initialValue``: "Extra bits are truncated
  from the MSB (leftmost)".
* XTCE 1.1 schema: ``BinaryDataEncodingType``'s ``SizeInBits`` (line
  2289), no annotation; ``BinaryDataType``'s ``initialValue`` (lines 1987
  and 1989): "Extra bits are truncated from the MSB (leftmost)".
* 660.1-G-2: 4.3.2.5.2, "Uncalibrated ParameterTypes", Table 4-10,
  "Settings for Uncalibrated BinaryParameterType", p. 4-114: a binary
  ``SizeInBits`` of "1+", with an example of 255 bits; nothing on how the
  bits map to bytes.
* 660.0-B-2: as XTCE 1.2, p. 17; and through Annex A, the XTCE 1.2
  schema.

tcs-xtce's reading: `undefined 5 in the manual
<tcs-xtce.html#reading-undefined-5>`__.
