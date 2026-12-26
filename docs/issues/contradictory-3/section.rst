.. _contradictory 3:

Contradictory 3: The form of a byte order list
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description contradicts itself, and the XTCE 1.2 and 1.3
schemas it describes. XTCE 1.1 has a ``ByteOrderList`` element of ``Byte``
elements, each with a ``byteSignificance``; XTCE 1.2 and 1.3 have instead a
``byteOrder`` attribute holding ``mostSignificantByteFirst``,
``leastSignificantByteFirst`` or a comma-separated list of significances.
The Element Description says the element "has been reworked in XTCE 1.2 to
be a text-based attribute", but its example of byte order (4.3.2.2.5.4) and
its note on a container's ``BinaryEncoding`` (4.3.4.7) still use the XTCE
1.1 element, which neither later schema has.

Locations:

* XTCE 1.3 specification: 6.1.2.1, "ParameterTypeSet", p. 7: "The byte
  order in the case of multi byte integers can also be specified", without
  its form.
* XTCE 1.3 schema: ``DataEncodingType``'s ``byteOrder`` attribute (line
  3992) of ``ByteOrderType`` (line 4603), a union of
  ``ByteOrderCommonType`` (line 4609) and ``ByteOrderArbitraryType`` (line
  4618), a pattern of comma-separated numbers; no ``ByteOrderList``.
* XTCE 1.2 specification: as XTCE 1.3, p. 7.
* XTCE 1.2 schema: the same, ``byteOrder`` (line 3760), ``ByteOrderType``
  (line 4329), ``ByteOrderCommonType`` (line 4335),
  ``ByteOrderArbitraryType`` (line 4344).
* XTCE 1.1 specification: 7.1.2.1, "ParameterTypeSet", p. 8, as XTCE 1.3;
  A.2, "Schema Text", p. 60, reprints the 1.1 schema's ``ByteOrderList``.
* XTCE 1.1 schema: ``DataEncodingType``'s ``ByteOrderList`` element (line
  2153) of ``ByteOrderType`` (line 2363), "An ordered list of bytes where
  the order of the bytes is in stream order".
* 660.1-G-2: 4.3.2.2.5.4, "ByteOrder Attribute", p. 4-25: "The
  ByteOrderList element has been reworked in XTCE 1.2 to be a text-based
  attribute.", then the example ``<xtce:ByteOrderList>`` with
  ``<xtce:Byte byteSignificance="2"/>`` (pp. 4-25 and 4-26); 4.3.4.7,
  "BinaryEncoding Element", p. 4-137: "BinaryEncoding/ByteOrderList".
* 660.0-B-2: as XTCE 1.2, p. 17, and through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 3 in the manual
<tcs-xtce.html#reading-contradictory-3>`__.

Why no option: a document must validate with the schema (XTCE 1.3, 6.3, p. 16),
and the XTCE 1.3 schema has only the ``byteOrder`` attribute (line 3992), into
which the Element Description itself says the element was reworked (4.3.2.2.5.4,
p. 4-25); XTCE 1.1's ``ByteOrderList`` matters only for XTCE 1.1 documents.

Differences between XTCE versions that bear on it: `1112-089
<xtce-version-differences.html#v1112-089>`__, `1112-090
<xtce-version-differences.html#v1112-090>`__, `1112-091
<xtce-version-differences.html#v1112-091>`__, `1112-151
<xtce-version-differences.html#v1112-151>`__, `1112-152
<xtce-version-differences.html#v1112-152>`__, `1112-197
<xtce-version-differences.html#v1112-197>`__, `1112-203
<xtce-version-differences.html#v1112-203>`__, `1112-204
<xtce-version-differences.html#v1112-204>`__.
