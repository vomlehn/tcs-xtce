.. _ambiguous 11:

Ambiguous 11: What ``reflectData`` reflects
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

In XTCE 1.3, ``CRCType``'s ``reflectData`` is the "Endianness of the input
data, true=little, false=big", which reads as a byte order, while the same
type's annotation says ``reflectData`` and ``reflectRemainder`` "reverse
the bit order in the incoming data and/or the result", the usual meaning
in models of CRCs: the bits of each byte reflected. XTCE 1.2 has only the
second.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``CRCType`` (line 3919), its annotation (line 3921):
  "reflectData and reflectRemainder may also be specified to reverse the
  bit order in the incoming data and/or the result."; ``reflectData``
  (line 3945), annotation (line 3947): "Endianness of the input data,
  true=little, false=big."; ``reflectRemainder`` (lines 3950 and 3952):
  "Endianness of the output data"; also a ``direction`` (line 3955) of
  ``BitOrderType``, "The direction to perform the CRC calculation."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``CRCType`` (line 3730), its annotation (line 3737):
  "to reverse the bit order in the incoming data and/or the result";
  ``reflectData`` (line 3747) and ``reflectRemainder`` (line 3748),
  unannotated.
* XTCE 1.1 specification and schema: not addressed; the 1.1 schema's
  ``CRC`` (line 2525) has no reflection.
* 660.1-G-2: not addressed; 4.3.2.2.5.3, "ErrorDetectCorrect Element", p.
  4-25: "Other CRC details may need to be stored in AncillaryData."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 11 in the manual
<tcs-xtce.html#reading-ambiguous-11>`__.

For a CRC with ``reflectData="true"``, ``--resolve-open data-reflect``
gives a choice of readings. Reading it as a byte order needs the size of
the words whose bytes are ordered, which XTCE never gives: `incomplete
23`_. ``reflectRemainder`` is a separate point
(`ambiguous 109`_), with its own option, ``remainder-reflect``.

Differences between XTCE versions that bear on it: `1213-027
<xtce-version-differences.html#v1213-027>`__, `1213-028
<xtce-version-differences.html#v1213-028>`__.

Why no option for XTCE 1.2 documents: XTCE 1.2's schema gives the
attribute no annotation of its own, and ``CRCType``'s annotation reverses
the bit order; the point stays open for XTCE 1.3 documents.
