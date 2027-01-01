4. .. _reading-undefined-4:

   **Bit and byte order on strings and binary** (`undefined 4`_).
   tcs-xtce makes each byte of a string or of binary data whose
   ``bitOrder`` is ``leastSignificantBitFirst`` least significant bit
   first, so ``AC``, ``41 43``, is sent as ``82 C2``. Binary data of more
   than a byte that isn't whole bytes is ``partial-bit-order-binary``'s
   (`reading-undefined-3`_). ``leastSignificantByteFirst`` makes
   ``UTF-16`` and ``UTF-32`` little endian after their byte order mark.

   Why no option for the bytes: the specification says only that a string
   or binary encoding "specifies the bit order", and the Element
   Description settles what it means. ``bitOrder`` is "present in every
   DataEncoding", and it orders the bits "Within each byte"
   (4.3.2.2.5.4, p. 4-26; `reading-ambiguous-2`_), all encodings sharing
   ``DataEncodingType`` (4.3.2.2.5.1, p. 4-24), so a string's or binary
   data's bytes are ordered so too, as `Where the Element Description
   settles a point`_ says tcs-xtce then does. Earlier versions refused
   every such string or binary encoding under ``--resolve-open
   string-bit-order:reject``.

   Whether a string's ``bitOrder`` lays out its size tag too is left open:
   the schema says only that "SizeTag must be an unsigned Integer"
   (``LeadingSizeType``). By default tcs-xtce refuses a
   ``leastSignificantBitFirst`` string with a size tag as unsupported
   (``--resolve-open string-bit-order:reject``).
   ``string-bit-order:per-byte`` reads the tag as an integer in the
   string's bit order, each byte's bits reversed, its bytes in the order
   ``size-tag-byte-order`` gives or, for a tag that isn't whole bytes, as
   ``partial-bit-order`` (`reading-undefined-3`_) says;
   ``string-bit-order:tcsxtce-0`` and ``all:tcsxtce-0`` give it too. It is
   tcs-xtce's own reading: it applies the encoding's ``bitOrder`` to the
   tag as to the string.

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
   rather than ``00 01 41``. Least significant bit first too, under
   ``string-bit-order:per-byte``, the tag's bits are then one string, least
   significant first, whichever reading ``partial-bit-order`` gives, as each
   of its readings lays out such a value so. A tag that isn't whole bytes, most
   significant bit first, is refused as unsupported under
   ``as-declared``, as XTCE gives no layout for such an integer either
   (`undefined 3`_; see `Limitations`_). The generated code of every
   language and the run-time codec read the tag alike.
