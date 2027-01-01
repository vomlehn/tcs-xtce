.. _ambiguous 2:

Ambiguous 2: ``bitOrder`` and ``byteOrder`` together
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description's example of a byte order list is a 24-bit value
with ``bitOrder="leastSignificantBitFirst"``, its most significant byte
sent first. It says both "Within each byte in this construction, the bits
are ordered from low-bit first to high-bit" and "The bit ordering applies
to the entire construction". The second could also mean that the bit order
reverses the whole value, bytes included. Nothing else says how the two
attributes combine.

Locations:

* XTCE 1.3 specification: 6.1.2.1, "ParameterTypeSet", p. 7: an integer
  encoding "specifies the bit order" and "The byte order in the case of
  multi byte integers can also be specified", nothing on how they combine.
* XTCE 1.3 schema: ``DataEncodingType``'s ``bitOrder`` (lines 3987 and
  3989) and ``byteOrder`` (line 3992), whose annotation (line 3994) is
  "Describes the endianness of the encoded value."; ``ByteOrderArbitraryType``
  (lines 4618 and 4620) describes byte lists only.
* XTCE 1.2 specification: 6.1.2.1, "ParameterTypeSet", p. 7, as XTCE 1.3.
* XTCE 1.2 schema: ``DataEncodingType``'s ``bitOrder`` (line 3759) and
  ``byteOrder`` (line 3760), neither annotated; ``ByteOrderArbitraryType``
  (lines 4344 and 4346) as XTCE 1.3.
* XTCE 1.1 specification: 7.1.2.1, "ParameterTypeSet", p. 8, as XTCE 1.3;
  A.2, "Schema Text", p. 60, reprints the 1.1 schema's two.
* XTCE 1.1 schema: ``DataEncodingType``'s ``ByteOrderList`` element (lines
  2153 and 2155): "First byte in list is the first in the stream", and
  ``bitOrder`` (line 2159); nothing on how they combine.
* 660.1-G-2: 4.3.2.2.5.4, "ByteOrder Attribute", p. 4-25: the example,
  ``bitOrder="leastSignificantBitFirst" sizeInBits="24"``; p. 4-26: "Within
  each byte in this construction, the bits are ordered from low-bit first
  to high-bit." and "The bit ordering applies to the entire construction."
  The example receives the most significant byte first, which the second
  sentence, read as reversing the whole value, would contradict, so the
  section settles the point (see the reading).
* 660.0-B-2: as XTCE 1.2, p. 17.

tcs-xtce's reading: `ambiguous 2 in the manual
<tcs-xtce.html#reading-ambiguous-2>`__.
