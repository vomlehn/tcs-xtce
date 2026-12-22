.. _incomplete 25:

Incomplete 25: What ``fletcher4`` to ``fletcher32`` compute
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Fletcher's checksum (J. G. Fletcher, "An Arithmetic Checksum for Serial
Transmissions", IEEE Transactions on Communications, 1982) keeps two
running sums of the data's words, A, the sum of the words, and B, the
sum of A after each word, but leaves choices that change the value:

* how the sums are added: in ones' complement, a carry out of the top
  added back at the bottom, so that a sum may be all ones, or modulo one
  less than a power of two, so that it may not;
* which sum is given first, in the upper half of the value;
* the byte order of ``fletcher32``'s 16-bit words.

What defines what:

* RFC 1146 defines the 8-bit algorithm (Appendix I), ``fletcher16``:
  two ones' complement 8-bit accumulators over the octets, A in the
  first byte and B in the second. Its 16-bit algorithm (Appendix II),
  ``fletcher32``, is the same on 16-bit words, an odd octet padded with
  a zero octet; it puts A in the TCP header's checksum field and B in an
  option, so it says neither how the two make one 32-bit value nor, in
  so many words, the byte order of its words. tcs-xtce's ``a-first``
  follows it, with A first and the words most significant octet first,
  as TCP sends them.
* The published Fletcher-16 check values, such as ``1EDE`` for the ASCII
  digits ``123456789``, and the Rust ``fletcher`` crate and Jacksum's
  Fletcher's Checksum, which reproduce them, add the sums modulo 255 and
  give B in the upper half (tcs-xtce's ``b-first``, which is what
  tcs-xtce 0 computed). The ``fletcher`` crate does the same for
  Fletcher-32 modulo 65535; its published Fletcher-32 values are of
  16-bit words least significant octet first (tcs-xtce's
  ``b-first-little-endian``).
* Nothing tcs-xtce knows of defines ``fletcher4`` or ``fletcher8``, so
  those are refused.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ChecksumType`` (line 2488), ``fletcher4`` to
  ``fletcher32`` (lines 2520 to 2523), not defined.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``ChecksumType`` (line 2378), the same.
* XTCE 1.1 specification and schema: no ``Checksum``.
* 660.1-G-2: 4.3.2.2.5.3, "ErrorDetectCorrect Element", p. 4-25,
  unfinished for the checksum.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `incomplete 25 in the manual
<tcs-xtce.html#reading-incomplete-25>`__.
