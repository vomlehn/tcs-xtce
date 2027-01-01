2. .. _reading-ambiguous-2:

   ``bitOrder`` **and** ``byteOrder`` **together** (`ambiguous 2`_).
   tcs-xtce reverses the bits within each byte of a
   ``leastSignificantBitFirst`` value of whole bytes, the bytes in the
   order ``byteOrder`` gives, so a 16-bit value holding ``0x1234``, most
   significant byte first, is ``48 2C``, and least significant byte first,
   ``2C 48``. This covers integers, floats and a string's size tag of whole
   bytes, whose bytes ``size-tag-byte-order`` orders
   (`reading-undefined-4`_). A value or size tag of more than a byte that
   isn't whole bytes is governed by ``partial-bit-order`` instead
   (`reading-undefined-3`_); a string's characters and binary data are
   bytes, each least significant bit first (`reading-undefined-4`_).

   Why no option: the specification and the schemas don't say how the two
   attributes combine, and the Element Description settles it. Its example
   (4.3.2.2.5.4, pp. 4-25 and 4-26) is a 24-bit
   ``leastSignificantBitFirst`` value whose most significant byte is
   received first, and it says that "Within each byte in this construction,
   the bits are ordered from low-bit first to high-bit". Its next sentence,
   "The bit ordering applies to the entire construction", can't mean that
   the whole value's bits are reversed, for that would send its least
   significant byte first, against the byte order the same example
   states; it says that the bit order holds in every byte. So tcs-xtce
   follows the example, as `Where the Element Description settles a
   point`_ says it then does. Earlier versions had a ``--resolve-open``
   option for the point, ``bit-order-scope``, which refused such a value
   by default; its reading ``per-byte``, tcs-xtce 0's, is what tcs-xtce
   now always does, and its reading ``whole-value`` is gone, as no
   implementation is known to read the point so.
