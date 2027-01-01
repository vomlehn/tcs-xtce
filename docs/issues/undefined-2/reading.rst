2. .. _reading-undefined-2:

   **Fields of different bit order in one octet** (`undefined 2`_).
   tcs-xtce lets them share one: each field takes the next of the stream's
   bits, and its ``bitOrder`` orders its own bits alone, so every octet's
   bits are numbered one way, from its most significant, the first sent
   (`reading-undefined-1`_), whatever bit order its fields have. A 4-bit
   ``mostSignificantBitFirst`` field holding 5 then a 4-bit
   ``leastSignificantBitFirst`` one holding 3 are the octet ``5C``. Bits
   that belong to no field, or to a ``FixedValueEntry``, which has no
   ``bitOrder``, share an octet with a field of either order.

   Why no option: the specification and the schemas say only that each
   encoding has a bit order, and the Element Description settles what
   follows from it. It defines ``bitOrder`` by which of a value's bits "is
   the first bit in the stream" (4.3.2.2.5.2, p. 4-24), which concerns that
   value's bits alone, and places entries without a location "back to back"
   with no gap (4.3.4.8.10.2.2, pp. 4-147 and 4-148), as the schema's
   ``LocationInContainerInBitsType`` has an entry follow "contiguously from
   the last occupied bit of the previous entry" (XTCE 1.3 schema, line 587;
   XTCE 1.2, line 550). So the second field starts at the bit after the
   first, wherever in an octet that falls, and nothing lets a field's bit
   order move another's bits, as `Where the Element Description settles a
   point`_ says tcs-xtce then does. Earlier versions had a
   ``--resolve-open`` option for the point, ``mixed-bit-order``, which
   refused such a packet by default; its reading ``share-octet``, tcs-xtce
   0's, is what tcs-xtce now always does.
