.. _incomplete 26:

Incomplete 26: CRC parameters with bits above the width
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``CRC`` gives its ``Polynomial``, ``InitRemainder`` and ``FinalXOR``
as hexadecimal binary, so in whole octets, and its ``width`` in bits.
The schema writes the polynomial as a number without its top term, as
CRC-32's ``04C11DB7``, so the values are right-aligned: a width that
isn't a multiple of 8 leaves bits above it in the octets. Nothing says
what bits set there mean: an error, or bits to be cut off, as the
polynomial's top term written out might be.

What defines what: Python's crcmod, a widely used CRC library, writes a
polynomial with its top term, x to the width, as bit ``width`` set: CRC-8
as ``107`` (tcs-xtce's ``full-polynomial``, for that bit of the
``Polynomial`` only). Nothing tcs-xtce knows of gives a meaning to bits
above that, or to bits above the width in ``InitRemainder`` or
``FinalXOR``, so those are refused.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``CRCType`` (line 3919), its annotation, which gives
  CRC-32's "truncated hex value" as ``0x04C11DB7``; ``Polynomial``,
  ``InitRemainder`` and ``FinalXOR`` (lines 3924, 3929 and 3934), of
  type ``hexBinary``; ``width`` (line 3940), the size of the shift
  register. None says what a set bit above the width means.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``CRCType`` (line 3730), its ``Polynomial``,
  ``InitRemainder`` and ``FinalXOR`` (lines 3742 to 3744), the same.
* XTCE 1.1 specification and schema: the ``CRC`` of
  ``ErrorDetectCorrectType`` (schema line 2525) has a ``Polynomial`` of
  terms and no width, so the point doesn't arise.
* 660.1-G-2: not addressed beyond 4.3.2.2.5.3, "ErrorDetectCorrect
  Element", p. 4-25.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `incomplete 26 in the manual
<tcs-xtce.html#reading-incomplete-26>`__.
