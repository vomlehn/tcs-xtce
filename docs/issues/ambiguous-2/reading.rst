2. .. _reading-ambiguous-2:

   ``bitOrder`` **and** ``byteOrder`` **together** (`ambiguous 2`_).
   The readings differ only for a ``leastSignificantBitFirst`` value of
   more than a byte that is whole bytes, whose bytes aren't least
   significant first: by default tcs-xtce refuses one as unsupported
   (``--resolve-open bit-order-scope:reject``).
   ``bit-order-scope:per-byte`` takes the first reading, which the
   Element Description's example shows (4.3.2.2.5.4, p. 4-26, "Within
   each byte in this construction, the bits are ordered from low-bit
   first to high-bit"): the bits are reversed within each byte, and the
   bytes are in the order ``byteOrder`` gives, so a 16-bit value holding
   ``0x1234``, most significant byte first, is ``48 2C``;
   ``bit-order-scope:tcsxtce-0`` and ``all:tcsxtce-0`` give it too.
   ``bit-order-scope:whole-value`` takes the second (the same section,
   "The bit ordering applies to the entire construction"): the whole
   value's bits are reversed, its least significant bit sent first
   whatever ``byteOrder`` says, so the same value is ``2C 48``, as
   ``partial-bit-order:whole-value`` lays out a value that isn't whole bytes.
   A value whose bytes are least significant first is ``2C 48`` by both,
   and refused by neither.

   ``bit-order-scope`` governs integers, floats and a string's size tag,
   which is an integer in the string's bit order, its bytes most
   significant first. A value or size tag of more than a byte that isn't
   whole bytes is governed by ``partial-bit-order`` instead
   (`reading-undefined-3`_). A string's characters and binary data,
   which are bytes, not numbers, are governed by ``string-bit-order``
   (`reading-undefined-4`_), which says whether a
   ``leastSignificantBitFirst`` one is read at all; its size tag is then
   laid out as ``bit-order-scope`` or ``partial-bit-order`` says.
