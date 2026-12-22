.. _ambiguous 1:

Ambiguous 1: What ``bitOrder`` means
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Every data encoding has a ``bitOrder``, ``mostSignificantBitFirst`` or
``leastSignificantBitFirst``, but XTCE says only that it "Describes the bit
ordering of the encoded value". That could be the order in which the
value's bits are sent, or the order in which they are numbered within each
octet (the layout of C bit fields). The Element Description settles it as
the first: it says which bit "is the first bit in the stream". It doesn't
say whether that applies to the whole value or to each octet of it (see
`ambiguous 2`_).

Locations:

* XTCE 1.3 specification: 6.1.2.1, "ParameterTypeSet", p. 7: each encoding
  "specifies the bit order", without saying what that is.
* XTCE 1.3 schema: ``DataEncodingType``'s ``bitOrder`` (line 3987), its
  annotation (line 3989): "Describes the bit ordering of the encoded
  value."; ``BitOrderType`` (lines 3821 and 3823): "most significant bit
  first and least significant bit first".
* XTCE 1.2 specification: 6.1.2.1, "ParameterTypeSet", p. 7, as XTCE 1.3.
* XTCE 1.2 schema: ``DataEncodingType``'s ``bitOrder`` (line 3759) has no
  annotation; ``BitOrderType`` (lines 3660 and 3662) as XTCE 1.3.
* XTCE 1.1 specification: 7.1.2.1, "ParameterTypeSet", p. 8: "specifies the
  bit order"; A.2, "Schema Text", p. 60, reprints the 1.1 schema's
  attribute.
* XTCE 1.1 schema: ``DataEncodingType``'s ``bitOrder`` (line 2159), an
  anonymous enumeration with no annotation.
* 660.1-G-2: 4.3.2.2.5.2, "bitOrder Attribute", p. 4-24: "whether the Most
  Significant Bit (MSB) or Least Significant Bit (LSB) is the first bit in
  the stream".
* 660.0-B-2: as XTCE 1.2, p. 17.

tcs-xtce's reading: `ambiguous 1 in the manual
<tcs-xtce.html#reading-ambiguous-1>`__.

Why no option: the specification and the schemas leave what ``bitOrder`` means
open, and the Element Description settles it as which bit "is the first bit in
the stream" (4.3.2.2.5.2, p. 4-24), so tcs-xtce follows it (`where the Element
Description settles a point
<tcs-xtce.html#where-the-element-description-settles-a-point>`__). Whether that
order runs across the whole value or within each octet stays open, as
`ambiguous 2`_.
