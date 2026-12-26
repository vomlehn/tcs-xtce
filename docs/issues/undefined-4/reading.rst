4. .. _reading-undefined-4:

   **Bit and byte order on strings and binary** (`undefined 4`_).
   XTCE describes ``bitOrder`` only for numbers, so by default tcs-xtce
   refuses a string or binary encoding with ``leastSignificantBitFirst``
   as unsupported (``--resolve-open string-bit-order:reject``).
   ``string-bit-order:per-byte`` makes each byte least significant bit
   first, so ``AC``, ``41 43``, is sent as ``82 C2``, and reads a string's
   size tag as an integer in that bit order, laid out as
   ``bit-order-scope`` (`reading-ambiguous-2`_) or, for a tag that isn't
   whole bytes, ``partial-bit-order`` (`reading-undefined-3`_) says;
   ``string-bit-order:tcsxtce-0`` and ``all:tcsxtce-0`` give it too. It is
   tcs-xtce's own reading: it applies the Element Description's
   ``bitOrder``, "whether the Most Significant Bit (MSB) or Least
   Significant Bit (LSB) is the first bit in the stream" (4.3.2.2.5.2,
   p. 4-24), to each byte, as a number of 8 bits, and the schema's "SizeTag
   must be an unsigned Integer" to the tag (``LeadingSizeType``), but no
   document says a string's or binary data's bytes are numbers.
   ``leastSignificantByteFirst`` makes ``UTF-16`` and ``UTF-32`` little
   endian after their byte order mark.

   Nor does XTCE say whether a string's ``byteOrder`` lays out its size
   tag. By default tcs-xtce refuses a string with ``byteOrder``
   ``leastSignificantByteFirst`` whose size tag is more than a byte as
   unsupported (``--resolve-open size-tag-byte-order:reject``), the only
   case where the readings differ.
   ``size-tag-byte-order:most-significant-first`` lays the tag out most
   significant byte first whatever ``byteOrder`` says, as tcs-xtce 0
   did; ``size-tag-byte-order:tcsxtce-0`` and ``all:tcsxtce-0`` give it
   too. ``size-tag-byte-order:as-declared`` lays it out as ``byteOrder``
   says, as an unsigned integer of the encoding's ``bitOrder`` and
   ``byteOrder``: a 16-bit tag of 1 before ``A`` is sent ``01 00 41``,
   rather than ``00 01 41``. Least significant bit first too, the tag's
   bits are then one string, least significant first, whatever
   ``bit-order-scope`` says and whichever reading ``partial-bit-order`` gives,
   as each of their readings lays out such a value so. A tag that isn't whole bytes, most
   significant bit first, is refused as unsupported under
   ``as-declared``, as XTCE gives no layout for such an integer either
   (`undefined 3`_; see `Limitations`_). The generated code of every
   language and the run-time codec read the tag alike.
