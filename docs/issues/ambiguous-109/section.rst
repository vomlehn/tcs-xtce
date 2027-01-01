.. _ambiguous 109:

Ambiguous 109: What ``reflectRemainder`` does to a CRC's remainder
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

In XTCE 1.3, ``CRCType``'s annotation says ``reflectRemainder`` reverses
the bit order of the result, while the attribute's own annotation calls
it the "Endianness of the output data". Reversing the remainder's bits,
as the usual model of CRCs does, and putting its bytes in the other
order give different checksums on every CRC of 2 bits or more: on one
byte, a byte order changes nothing, while reflecting it changes its
bits. A remainder that isn't a whole number of bytes has no byte order.
The same point for ``reflectData`` is `ambiguous 11`_, where a byte
order can't be computed; here it can. XTCE 1.2 has only the bit reading.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``CRCType`` (line 3919), its annotation (line 3921):
  "reflectData and reflectRemainder may also be specified to reverse the
  bit order in the incoming data and/or the result."; ``FinalXOR``
  (line 3934), added "to the final shift register value before output";
  ``reflectRemainder`` (line 3950), annotation (line 3952): "Endianness
  of the output data, true=little, false=big."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``CRCType`` (line 3730), its annotation (line 3737):
  "to reverse the bit order in the incoming data and/or the result";
  ``reflectRemainder`` (line 3748), unannotated.
* XTCE 1.1 specification and schema: not addressed; the 1.1 schema's
  ``CRC`` (line 2525) has no reflection.
* 660.1-G-2: not addressed.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 109 in the manual
<tcs-xtce.html#reading-ambiguous-109>`__.

Why no option for XTCE 1.2 documents: XTCE 1.2's schema gives the
attribute no annotation of its own, and ``CRCType``'s annotation reverses
the bit order; the point stays open for XTCE 1.3 documents.
