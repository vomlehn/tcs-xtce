6. .. _reading-incomplete-6:

   **How many bits binary data that isn't whole bytes occupies**
   (`incomplete 6`_). Under ``--resolve-open binary-span:exact-bits``,
   tcs-xtce 0's reading, binary data of a fixed size that isn't whole
   bytes occupies its ``SizeInBits`` exactly, and the next entry follows
   at once, as the schema's words read most plainly: ``SizeInBits`` is
   the "Number of bits this value occupies on the stream" (XTCE 1.3
   schema, ``BinaryDataEncodingType``, lines 3863 and 3865), and an entry
   "follows contiguously from the last occupied bit of the previous entry"
   (``LocationInContainerInBitsType``, lines 585 and 587). Under
   ``binary-span:whole-bytes``, tcs-xtce's own reading, it occupies its
   ``SizeInBits`` rounded up to whole bytes: its own bits, then padding to
   the end of its last byte, which encoding fills with zeros and which
   ``unused-bits`` governs as it does other bits no entry occupies (see
   `reading-undefined-6`_). So 12 bits ``ABC`` and then an 8-bit ``5D``
   are ``AB C5 D0`` under ``exact-bits`` and ``AB C0 5D`` under
   ``whole-bytes``. How the value's bits map to its bytes is
   `undefined 5`_, which ``binary-partial`` reads. The generated code of
   every language and the run-time codec read it alike, in arrays and
   aggregates too.

   By default tcs-xtce refuses such data as unsupported where the
   readings differ (``--resolve-open binary-span:reject``): where
   anything but criteria follows it in its packet, an element or member
   of the same value included; where the packet's last entry is placed
   from its end; where it is in transformed data, whose size the
   transform measures; and where a container's ``SizeInBits`` covers it.
   Data that ends its packet, with nothing measuring it, is taken, as the
   packet is sent in the same whole bytes either way. The reading of
   tcs-xtce 0 is ``binary-span:exact-bits``, which
   ``binary-span:tcsxtce-0`` and ``all:tcsxtce-0`` give too.

   Where another value gives the size (a ``DynamicValue`` or a
   ``DiscreteLookupList``) and ``binary-partial:right-aligned`` lets it
   be other than whole bytes, the same readings apply as each packet is
   read, decoding and encoding alike, since only the packet says whether
   the size is whole bytes (the user's decision of 2026-12-30). Under
   ``reject`` the packet, not the document, is refused, with
   ``BinarySpan``, where its size isn't whole bytes and the readings
   differ in that packet: where an entry with bits follows the data,
   the packet's last entry is placed from its end, the data is in
   transformed data, or a container's ``SizeInBits`` covers it. An entry
   that the packet leaves out, or that has no bits, doesn't count. A
   packet whose size is whole bytes, or whose data ends it, is taken.
   Under ``whole-bytes`` the bits after the data in its last byte are
   bits no entry occupies, which ``unused-bits`` governs. So with an
   8-bit ``N`` of 4 giving the size of binary data ``A``, then a 4-bit
   ``3``, the packet is ``04 A3`` under ``exact-bits`` and ``04 A0 30``
   under ``whole-bytes``, and ``reject`` refuses it, while taking the
   same packet with ``N`` 8.
