.. _ambiguous 3:

Ambiguous 3: ``FixedValueEntry`` values
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``FixedValueEntry``'s ``binaryValue`` is ``xs:hexBinary``, a whole number
of octets, but its ``sizeInBits`` may be any size. The value "should be in
network byte order", and "If the value is larger, the most significant
unnecessary bits are dropped", but for a size that isn't a whole number of
octets nothing says which bits of the hexadecimal value those are: the high
bits of the value read as a big-endian number (``A5`` in 4 bits is ``5``),
or the bits after the first ``sizeInBits`` written (``A5`` in 4 bits is
``A``). Nor is it said how a value shorter than its size is filled.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ArgumentFixedValueEntryType`` (line 333), its
  ``binaryValue`` (line 344), annotation (line 346): "should have sufficient
  bit length to accomodate the size in bits", "the most significant
  unnecessary bits are dropped" and "should be in network byte order";
  ``sizeInBits`` (line 349).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotation, ``ArgumentFixedValueEntryType``'s
  ``binaryValue`` (lines 296, 307 and 309); ``sizeInBits`` (line 312).
* XTCE 1.1 specification: not addressed; A.2, "Schema Text", p. 44,
  reprints the 1.1 schema's element.
* XTCE 1.1 schema: not addressed; ``CommandContainerEntryListType``'s
  ``FixedValueEntry`` (line 1263) has ``binaryValue`` (line 1267) and an
  optional ``sizeInBits`` (line 1268), with no annotation.
* 660.1-G-2: 4.4.5.2.4.5, "FixedValueEntry Element", p. 4-167: the example
  ``binaryValue="5A" sizeInBits="7"``, whose value fits in 7 bits, so it
  doesn't show which bits are dropped.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 3 in the manual
<tcs-xtce.html#reading-ambiguous-3>`__.

Differences between XTCE versions that bear on it: `1112-495
<xtce-version-differences.html#v1112-495>`__, `1112-497
<xtce-version-differences.html#v1112-497>`__.
