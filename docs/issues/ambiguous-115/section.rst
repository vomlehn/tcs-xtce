.. _ambiguous 115:

Ambiguous 115: Which Unix ``sum`` ``unix_sum`` is
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``Checksum`` named ``unix_sum`` is the checksum of the Unix ``sum``
command, but that command has two algorithms, both of 16 bits: BSD's,
which rotates the checksum right by one bit before adding each octet,
and System V's, which adds the octets and folds the total to 16 bits.
They give different values: over the ASCII digits ``123456789``, 53615
and 477. GNU ``sum`` computes either, BSD's by default (``-r``) and
System V's with ``-s``, and so defines both (tcs-xtce's ``bsd`` and
``sysv``). Minix's ``sum`` computes BSD's value, which Jacksum's
"sum (Minix)" prints in another form, so it is no third reading.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ChecksumType`` (line 2488), ``unix_sum`` (line
  2515), not defined.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``ChecksumType`` (line 2378), the same.
* XTCE 1.1 specification and schema: no ``Checksum``.
* 660.1-G-2: 4.3.2.2.5.3, "ErrorDetectCorrect Element", p. 4-25,
  unfinished for the checksum.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 115 in the manual
<tcs-xtce.html#reading-ambiguous-115>`__.
