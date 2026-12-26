2. .. _reading-undefined-2:

   **Fields of different bit order in one octet** (`undefined 2`_). By
   default tcs-xtce refuses a packet in which fields of different
   ``bitOrder`` may share an octet as unsupported (``--resolve-open
   mixed-bit-order:reject``): fields next to each other, across a gap a
   location leaves or a constant, or across an entry that may be absent.
   ``mixed-bit-order:share-octet`` lets them share one, and numbers every
   octet's bits one way, from its most significant, the first sent
   (`reading-undefined-1`_), whatever bit order its fields have, so a
   4-bit ``mostSignificantBitFirst`` field holding 5 then a 4-bit
   ``leastSignificantBitFirst`` one holding 3 are the octet ``5C``;
   ``mixed-bit-order:tcsxtce-0`` and ``all:tcsxtce-0`` give it too. It is
   tcs-xtce's own reading: the Element Description says what ``bitOrder``
   means for one value (4.3.2.2.5.2, p. 4-24), and nothing says how an
   octet that holds two is numbered. Bits that belong to no field,
   or to a ``FixedValueEntry``, which has no ``bitOrder``, share an octet
   with a field of either order.
