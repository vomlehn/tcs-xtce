.. _incomplete 24:

Incomplete 24: What ``sum8`` to ``sum32`` add
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``Checksum`` named ``sum8``, ``sum16``, ``sum24`` or ``sum32`` is a
sum of that many bits, but a sum of what: the octets covered, kept to
that many bits; words of that many bits; or those words added in ones'
complement, with each carry out of the top added back at the bottom, as
the Internet checksum adds 16-bit words. They give different values:
``sum16`` over the octets ``01 02 03`` is ``0006`` as octets and
``0402`` as 16-bit words.

What defines what: Jacksum 4.0.3, a reference implementation of many
checksums, computes its Sum8, Sum16, Sum24 and Sum32 as the sum of the
octets modulo 2 to that many bits (tcs-xtce's ``octets``, cited as a
definition only). RFC 1071 defines the Internet checksum: the ones'
complement of the ones' complement sum of 16-bit words, each most
significant octet first, an odd octet padded with a zero octet
(tcs-xtce's ``ones-complement``, for ``sum16`` only). Nothing tcs-xtce
knows of defines a plain sum of words, or a ones' complement sum of
other sizes, so those are refused.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ChecksumType`` (line 2488), its ``name`` (line
  2509), "named common checksum algorithms", ``sum8`` to ``sum32``
  (lines 2516 to 2519), none defined; ``hashSizeInBits`` (line 2536),
  which bears on the result's size, not on what is added.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``ChecksumType`` (line 2378), the same names.
* XTCE 1.1 specification and schema: no ``Checksum``.
* 660.1-G-2: 4.3.2.2.5.3, "ErrorDetectCorrect Element", p. 4-25,
  unfinished for the checksum ("The Checksum...").
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `incomplete 24 in the manual
<tcs-xtce.html#reading-incomplete-24>`__.
