.. _incomplete 6:

Incomplete 6: How many bits binary data that isn't whole bytes occupies
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A binary encoding's ``SizeInBits`` is the "Number of bits this value
occupies on the stream", and an entry with no location "follows
contiguously from the last occupied bit of the previous entry". That is
said of the value's bits, but a binary value is whole bytes: its
``initialValue`` is ``hexBinary``. Where ``SizeInBits`` isn't a multiple
of 8, nothing says whether the bits that fill out the value's last byte
are occupied too; how the value's bits map to its bytes is itself open
(`undefined 5`_). The value may occupy exactly ``SizeInBits`` bits, the
next entry following at once; or the whole bytes that hold it,
``SizeInBits`` rounded up, the bits after its own being padding. The two
differ wherever anything follows the value in its packet, or anything
measures the packet's or a container's size over it; where the value ends
its packet, the packet is sent in the same whole bytes either way.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.1, "ParameterTypeSet",
  p. 7: "BinaryDataEncoding: specifies the bit order, the size in bits".
* XTCE 1.3 schema: ``BinaryDataEncodingType``'s ``SizeInBits`` (lines
  3863 and 3865): "Number of bits this value occupies on the stream being
  encoded/decoded"; ``LocationInContainerInBitsType`` (lines 585 and
  587): "zero (0) is the default which means it follows contiguously from
  the last occupied bit of the previous entry"; ``BinaryDataType``'s
  ``initialValue`` (lines 3363 and 3365), of type ``hexBinary``.
* XTCE 1.2 specification: not addressed; 6.1.2.1, "ParameterTypeSet",
  p. 7: the same words.
* XTCE 1.2 schema: the same, ``SizeInBits`` (lines 3702 and 3704) and
  ``LocationInContainerInBitsType`` (lines 548 and 550).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``BinaryDataEncodingType``'s ``SizeInBits`` (line
  2289), no annotation; ``LocationInContainerInBits`` (lines 361 and
  363): "If no LocationInContainer value is given, the entry is assumed
  to begin immediately after the previous entry."
* 660.1-G-2: not addressed; 4.3.2.4.5.3.2, "BinaryDataEncoding—SizeInBits
  Element", p. 4-90: "SizeInBits is used to specify the length using
  FixedValue, DynamicValue, or DiscreteLookup."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

The schema and the Element Description settle it: the value occupies
its ``SizeInBits`` exactly, the next entry following at once:

* XTCE 1.3 schema, ``BinaryDataEncodingType``'s ``SizeInBits`` (line
  3865): the bits "this value occupies on the stream", which count only
  its own bits; ``LocationInContainerInBitsType`` (line 587): the next
  entry follows "contiguously from the last occupied bit".
* 660.1-G-2, 4.3.4.8.10.2.2, "referenceLocation Attribute", pp. 4-147
  and 4-148: entries with no location are placed "back to back" without
  a gap.

tcs-xtce's reading: `incomplete 6 in the manual
<tcs-xtce.html#reading-incomplete-6>`__.
