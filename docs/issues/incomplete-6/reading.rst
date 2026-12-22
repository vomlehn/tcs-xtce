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
