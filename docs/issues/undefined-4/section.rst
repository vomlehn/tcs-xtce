.. _undefined 4:

Undefined 4: Bit and byte order on strings and binary
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

``bitOrder`` and ``byteOrder`` are on every encoding, strings and binary
included, but XTCE describes them only for numbers. It doesn't say what
they mean for a string's bytes or code units, for its size tag, or for
binary data.

Locations:

* XTCE 1.3 specification: 6.1.2.1, "ParameterTypeSet", p. 7:
  "StringEncoding: specifies the bit order" and "BinaryDataEncoding:
  specifies the bit order", nothing more.
* XTCE 1.3 schema: ``DataEncodingType`` (line 3976), the parent of
  ``StringDataEncodingType`` and ``BinaryDataEncodingType``: ``bitOrder``
  (line 3987), "Describes the bit ordering of the encoded value", and
  ``byteOrder`` (line 3992), "Describes the endianness of the encoded
  value"; ``LeadingSizeType`` (lines 4185 and 4187): "SizeTag must be an
  unsigned Integer", with no order.
* XTCE 1.2 specification: 6.1.2.1, "ParameterTypeSet", p. 7: the same
  words.
* XTCE 1.2 schema: ``DataEncodingType`` (line 3752), ``bitOrder`` and
  ``byteOrder`` (lines 3759 and 3760) without annotations;
  ``LeadingSizeType`` (lines 3949 and 3951), the same annotation.
* XTCE 1.1 specification: 7.1.2.1, "ParameterTypeSet", p. 9:
  "StringEncoding: specifies the bit order" and "BinaryDataEncoding:
  specifies the bit order"; Annex A, p. 60, ``ByteOrderList`` "in
  multibyte parameters".
* XTCE 1.1 schema: ``DataEncodingType`` (line 2147): ``ByteOrderList``
  (lines 2153 and 2155), "in multibyte parameters", and ``bitOrder``
  (line 2159); ``LeadingSize`` (lines 2259 and 2261), "SizeTag must be an
  unsigned Integer".
* 660.1-G-2: 4.3.2.2.5.1, "General", p. 4-24: "All DataEncodings share
  the same parent schema type (DataEncodingType)"; 4.3.2.2.5.4,
  "ByteOrder Attribute", p. 4-26: ``bitOrder``, "which is present in every
  DataEncoding", orders the bits "Within each byte", which settles a
  string's and binary data's bytes (see the reading); 4.3.2.2.5.5.2,
  "encoding Attribute", p. 4-28: "Where the byte order is applicable, it
  may conflict with the byteOrder attribute"; 4.3.2.2.5.5.6,
  "SizeInBits/LeadingSize Element", p. 4-29: "The size should always be
  interpreted as an unsigned integer", with no order.
* 660.0-B-2: as XTCE 1.2, p. 17; and through Annex A, the XTCE 1.2
  schema.

tcs-xtce's reading: `undefined 4 in the manual
<tcs-xtce.html#reading-undefined-4>`__.
