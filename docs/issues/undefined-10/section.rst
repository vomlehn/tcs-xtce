.. _undefined 10:

Undefined 10: How a ``FixedValueEntry`` is ordered
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``FixedValueEntry`` has a ``binaryValue`` and a ``sizeInBits`` but no
encoding, so no ``bitOrder`` or ``byteOrder``. XTCE 1.2 and 1.3 say the
value is "in network byte order" and that "the most significant
unnecessary bits are dropped", but not in which bit order it is sent, nor
whether it is checked when decoding. XTCE 1.1 says nothing.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ArgumentFixedValueEntryType``'s ``binaryValue``
  (lines 344 and 346): "If the value is larger, the most significant
  unnecessary bits are dropped. The value provided should be in network
  byte order for encoding"; ``sizeInBits`` (lines 349 and 351): "The
  number of bits that this fixed/constant value should occupy in the
  sequence."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``ArgumentFixedValueEntryType``'s ``binaryValue``
  (lines 307 and 309) and ``sizeInBits`` (lines 312 and 314), the same
  annotations.
* XTCE 1.1 specification: not addressed; Annex A, p. 44,
  ``FixedValueEntry``, without annotations.
* XTCE 1.1 schema: not addressed; ``CommandContainerEntryListType``'s
  ``FixedValueEntry`` (line 1263), ``binaryValue`` and ``sizeInBits``
  without annotations.
* 660.1-G-2: 4.4.5.2.4.5, "FixedValueEntry Element", p. 4-167: "a literal
  fixed value that specifies with a specific sizeInBits", with the example
  ``binaryValue="5A" sizeInBits="7"``; no order.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 10 in the manual
<tcs-xtce.html#reading-undefined-10>`__.

Differences between XTCE versions that bear on it: `1112-495
<xtce-version-differences.html#v1112-495>`__.
