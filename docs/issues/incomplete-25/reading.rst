25. .. _reading-incomplete-25:

    **What** ``fletcher4`` **to** ``fletcher32`` **compute**
    (`incomplete 25`_). By default tcs-xtce refuses a ``Checksum`` named
    ``fletcher16`` or ``fletcher32`` as unsupported (``--resolve-open
    checksum-fletcher:reject``), as the readings give different values.
    It always refuses ``fletcher4`` and ``fletcher8``, which nothing it
    knows of defines. Every reading keeps Fletcher's two running sums
    (J. G. Fletcher, "An Arithmetic Checksum for Serial Transmissions",
    IEEE Transactions on Communications, 1982) over words of half the
    checksum's bits, both starting at 0: A adds each word, and B adds A
    after each word. RFC 1146 leaves how its 16-bit algorithm's two sums
    make one 32-bit value, and the byte order of its words, unsaid.

    * ``checksum-fletcher:a-first`` is RFC 1146's algorithm (Appendices
      I and II): A and B are ones' complement accumulators, each carry
      out of the top added back at the bottom, so that a sum may be all
      ones; A is given first, in the upper half. ``fletcher32``'s 16-bit
      words are taken most significant octet first, as TCP sends them,
      an odd octet padded with a zero octet. ``fletcher16`` over
      ``abcde`` gives ``f0c8``, and over the single octet ``ff``,
      ``ffff``.
    * ``checksum-fletcher:b-first`` adds the sums modulo 255 or 65535,
      and gives B first, in the upper half, the words most significant
      octet first, as the published Fletcher-16 check values give them,
      the Rust ``fletcher`` crate and Jacksum compute them, and tcs-xtce
      0 did, which ``checksum-fletcher:tcsxtce-0`` and
      ``all:tcsxtce-0`` give. ``fletcher16`` over ``abcde`` gives
      ``c8f0``, and over ``123456789``, ``1ede``.
    * ``checksum-fletcher:b-first-little-endian`` is ``b-first`` with
      ``fletcher32``'s 16-bit words least significant octet first, as
      the ``fletcher`` crate's published Fletcher-32 values are of them;
      ``fletcher32`` over ``abcde``, ``abcdef`` and ``abcdefgh`` gives
      ``f04fc729``, ``56502d2a`` and ``ebe19591``. ``fletcher16``, whose
      words are octets, is as ``b-first`` gives it.
