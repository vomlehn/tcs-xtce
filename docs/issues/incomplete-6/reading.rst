6. .. _reading-incomplete-6:

   **How many bits binary data that isn't whole bytes occupies**
   (`incomplete 6`_). tcs-xtce lays binary data of a fixed size that
   isn't whole bytes out in its ``SizeInBits`` exactly, and the next
   entry follows at once. So 12 bits ``ABC`` and then an 8-bit ``5D`` are
   ``AB C5 D0``. Where the data ends its packet, the rest of its last
   byte is bits no entry occupies, which ``unused-bits`` governs (see
   `reading-undefined-6`_). The same holds where another value gives the
   size (a ``DynamicValue`` or a ``DiscreteLookupList``) and
   ``binary-partial:right-aligned`` lets it be other than whole bytes, as
   each packet is read, decoding and encoding alike (the user's decision
   of 2026-12-30): with an 8-bit ``N`` of 4 giving the size of binary
   data ``A``, then a 4-bit ``3``, the packet is ``04 A3``. How the
   value's bits map to its bytes is `undefined 5`_, which
   ``binary-partial`` reads. The generated code of every language and the
   run-time codec read it alike, in arrays, aggregates, repeated
   containers and transformed data too, and whether or not a container's
   ``SizeInBits`` covers it.

   Why no option: the schema settles it. ``SizeInBits`` is, in the
   annotation's words, the "Number of bits this value occupies on the
   stream" (XTCE 1.3 schema, ``BinaryDataEncodingType``, line 3865; XTCE
   1.2 schema, line 3704), and an entry with no location "follows
   contiguously from the last occupied bit of the previous entry"
   (``LocationInContainerInBitsType``, 1.3 line 587, 1.2 line 550); the
   Element Description says entries with no location are placed "back to
   back" without a gap (660.1-G-2, 4.3.4.8.10.2.2, pp. 4-147 and 4-148).
   Laying the data out in whole bytes would either have the value occupy
   bits its ``SizeInBits`` doesn't count, or leave bits between it and
   the next entry, which the default location doesn't allow. Earlier
   versions offered ``--resolve-open binary-span`` with ``reject``,
   ``exact-bits`` and ``whole-bytes``; the option is gone, and
   ``exact-bits``, tcs-xtce 0's reading, is what tcs-xtce always does.
   The runtime libraries keep the other layouts (``SPAN_WHOLE``,
   ``SPAN_REJECT``, the ``BinarySpan`` error) for code those versions
   generated.
