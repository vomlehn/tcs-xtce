.. _undefined 2:

Undefined 2: Fields of different bit order in one octet
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Every encoding has a ``bitOrder``, most or least significant bit first,
but XTCE doesn't say whether two entries of different bit order may share
an octet, nor, if they may, which of the octet's bits each occupies.

Locations:

* XTCE 1.3 specification: 6.1.2.1, "ParameterTypeSet", p. 7: each
  encoding "specifies the bit order", nothing more.
* XTCE 1.3 schema: ``BitOrderType`` (line 3821): "Defines two bit-order
  types: most significant bit first and least significant bit first";
  ``DataEncodingType``'s ``bitOrder`` (lines 3987 and 3989): "Describes
  the bit ordering of the encoded value."
* XTCE 1.2 specification: 6.1.2.1, "ParameterTypeSet", p. 7: the same
  words.
* XTCE 1.2 schema: ``BitOrderType`` (line 3660), the same annotation;
  ``DataEncodingType``'s ``bitOrder`` (line 3759) has no annotation.
* XTCE 1.1 specification: 7.1.2.1, "ParameterTypeSet", pp. 8-9: each
  encoding "specifies the bit order"; Annex A, p. 60, ``bitOrder`` with
  no annotation.
* XTCE 1.1 schema: ``DataEncodingType``'s ``bitOrder`` (line 2159), an
  anonymous enumeration with no annotation.
* 660.1-G-2: 4.3.2.2.5.2, "bitOrder Attribute", p. 4-24: "whether the
  Most Significant Bit (MSB) or Least Significant Bit (LSB) is the first
  bit in the stream", for one value only; 4.3.4.8.10.2.2,
  "LocationInContainerInBits", pp. 4-147 and 4-148: entries without a
  location are "placed 'back to back' without gap", which, with the
  schema's ``LocationInContainerInBitsType`` (XTCE 1.3 schema, line 587;
  XTCE 1.2 schema, line 550), settles the point (see the reading).
* 660.0-B-2: as XTCE 1.2, p. 17; and through Annex A, the XTCE 1.2
  schema.

tcs-xtce's reading: `undefined 2 in the manual
<tcs-xtce.html#reading-undefined-2>`__.
