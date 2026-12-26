.. _undefined 26:

Undefined 26: A check value of another size than its field
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A CRC's ``width`` is the size of its shift register, which need not be the
size of the parameter that holds the value, and a checksum may compute more
bits than it emits, but nothing says how a value goes into a smaller or
larger field: which bits are kept, or what fills the rest.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``CRCType``'s ``width`` (line 3940), its annotation (line
  3942): "not necessarily the number of bits of the parameter holding the
  value"; ``ChecksumType``'s ``hashSizeInBits`` (lines 2536 and 2538): "may
  use a larger internal bucket size than the emitted value size in bits".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: not addressed; ``CRCType``'s ``width`` (line 3746) and
  ``ChecksumType``'s ``hashSizeInBits`` (line 2418) have no annotation.
* XTCE 1.1 specification and schema: not addressed; the ``CRC`` of
  ``ErrorDetectCorrectType`` (schema line 2525; specification Annex A.2,
  p. 66) has only a ``Polynomial``, no width.
* 660.1-G-2: not addressed; 4.3.2.2.5.3, "ErrorDetectCorrect Element",
  p. 4-25, says only that other CRC details "may need to be stored in
  AncillaryData".
* 660.0-B-2: not addressed (the XTCE 1.2 schema, through Annex A, has the
  attributes without annotation).

tcs-xtce's reading: `undefined 26 in the manual
<tcs-xtce.html#reading-undefined-26>`__.
