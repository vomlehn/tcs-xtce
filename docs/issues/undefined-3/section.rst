.. _undefined 3:

Undefined 3: ``byteOrder`` for sizes that aren't whole bytes
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

XTCE describes big and little endian, and byte lists "viewed as
representing memory", only for whole bytes. Nothing says what byte order
means for a value of, say, 12 or 20 bits: where its shorter group goes,
or whether such a value has a byte order at all. The 1.1 schema's list
was instead in "stream order". Nor does anything say how a
``leastSignificantBitFirst`` value of such a size is laid out, in either
byte order: whether its bits are reversed as one string, or in groups of
8 from its start; the same holds for a string's size tag of such a size,
which is "an unsigned Integer" in the string's encoding, and for binary
data of such a size, which is no integer, so has no most significant bit
for either to start from.

Locations:

* XTCE 1.3 specification: 6.1.2.1, "ParameterTypeSet", p. 7: "The byte
  order in the case of multi byte integers can also be specified".
* XTCE 1.3 schema: ``ByteOrderCommonType`` (line 4609): "most significant
  byte first (also known as big endian) and least significant byte first
  (also known as little endian)"; ``ByteOrderArbitraryType`` (lines 4618
  and 4620): "The list is viewed as representing memory, the first item in
  the list is address 0"; ``DataEncodingType``'s ``byteOrder`` (lines 3992
  and 3994): "Describes the endianness of the encoded value."
* XTCE 1.2 specification: 6.1.2.1, "ParameterTypeSet", p. 7: the same
  words.
* XTCE 1.2 schema: ``ByteOrderCommonType`` (line 4335) and
  ``ByteOrderArbitraryType`` (lines 4344 and 4346), the same annotations;
  ``DataEncodingType``'s ``byteOrder`` (line 3760) has none.
* XTCE 1.1 specification: 7.1.2.1, "ParameterTypeSet", p. 8: "The byte
  order in the case of multi byte integers can also be specified"; Annex A,
  p. 60, ``ByteOrderList``: "Used to describe an arbitrary byte order in
  multibyte parameters"; p. 63, ``ByteOrderType``: "the order of the bytes
  is in stream order".
* XTCE 1.1 schema: ``DataEncodingType``'s ``ByteOrderList`` (lines 2153
  and 2155): "Used to describe an arbitrary byte order in multibyte
  parameters. First byte in list is the first in the stream";
  ``ByteOrderType`` (lines 2363 and 2365): "An ordered list of bytes where
  the order of the bytes is in stream order".
* 660.1-G-2: 4.3.2.2.5.4, "ByteOrder Attribute", pp. 4-25 to 4-26: "the
  first Byte element in the list corresponds to the first item in the
  stream", with a 24-bit example; nothing on sizes that aren't whole
  bytes.
* 660.0-B-2: as XTCE 1.2, p. 17; and through Annex A, the XTCE 1.2
  schema.

tcs-xtce's reading: `undefined 3 in the manual
<tcs-xtce.html#reading-undefined-3>`__.
