1. .. _reading-contradictory-1:

   **A character set's own byte order and** ``byteOrder``
   (`contradictory 1`_). ``UTF-16`` and ``UTF-32`` are written with their
   mark, in the order ``byteOrder`` gives (``--resolve-open
   utf-byte-order:always-big-endian`` writes them big endian), read in the
   order the mark gives, and refused without one.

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

   By default tcs-xtce refuses a document that relies on the mark as
   unsupported too (``--resolve-open utf-byte-order:reject``); the reading
   above is ``utf-byte-order:follow-byte-order``, which ``tcsxtce-0`` and
   ``all:tcsxtce-0`` give too.
