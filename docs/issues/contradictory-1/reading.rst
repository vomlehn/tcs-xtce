1. .. _reading-contradictory-1:

   **A character set's own byte order and** ``byteOrder``
   (`contradictory 1`_). ``UTF-16`` and ``UTF-32`` are written with their
   mark, in the order ``byteOrder`` gives, read in the order the mark
   gives, and refused without one. There is no option for this: the
   schema says the mark shows "whether the data is encoded in big or
   little endian", so either may follow it (XTCE 1.3 schema, lines 4397
   and 4412; XTCE 1.2, lines 4128 and 4143), and that ``byteOrder``
   "Describes the endianness of the encoded value" (XTCE 1.3, line 3994;
   the Element Description gives the same for XTCE 1.2, whose attribute
   is unannotated: 4.3.2.2.5.4, p. 4-25). Writing big endian whatever
   ``byteOrder`` says would contradict a written
   ``leastSignificantByteFirst``. Earlier versions had a ``--resolve-open``
   option for the point, ``utf-byte-order``, which refused a little-endian
   ``UTF-16`` or ``UTF-32`` by default; its reading ``follow-byte-order``,
   tcs-xtce 0's, is what tcs-xtce now always does. Its reading
   ``always-big-endian``, which wrote them big endian as Java does, is gone:
   ``--match-implementation utf-byte-order:yamcs`` copies Java's, and so
   Yamcs's, ``UTF-16`` and ``UTF-32`` whole.

   A character set with a byte order of its own, ``UTF-16LE``,
   ``UTF-16BE``, ``UTF-32LE`` or ``UTF-32BE``, conflicts with a
   ``byteOrder`` that gives the other order, and, as the XTCE 1.2 and 1.3
   schemas give ``byteOrder`` the default ``mostSignificantByteFirst``,
   ``UTF-16LE`` and ``UTF-32LE`` conflict with an absent one too. By
   default, ``--resolve-open charset-byte-order:reject``, tcs-xtce refuses
   such an encoding as unsupported. The other readings each draw a
   warning:

   * ``charset-byte-order:charset-wins``: the character set's order is
     used, whether ``byteOrder`` is written or is the default. Source: the
     schema's annotations of ``UTF-16LE`` and the like ("will always be
     represented as little endian"). tcs-xtce 0 read it so, which
     ``charset-byte-order:tcsxtce-0`` and ``all:tcsxtce-0`` give too,
     without the warning where ``byteOrder`` is absent, as tcs-xtce 0
     gave none there.
   * ``charset-byte-order:attribute-wins``: ``byteOrder``'s order is used,
     the default ``mostSignificantByteFirst`` where it is absent. Source:
     the schema's ``byteOrder`` and its default.
   * ``charset-byte-order:written-wins``: a ``byteOrder`` written in the
     document wins over the character set's order, and the character
     set's order wins over the schema's default. Source: tcs-xtce's own.
