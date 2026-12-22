.. _ambiguous 21:

Ambiguous 21: When a CRC's ``InitRemainder`` is applied
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

XTCE 1.3 gives a CRC's ``InitRemainder`` as the value the shift register
holds before the CRC is computed, without saying which of the two usual
shift-register algorithms the register is in. In the direct algorithm,
the one table-driven code and the Rocksoft model of CRCs use (Ross N.
Williams, "A Painless Guide to CRC Error Detection Algorithms", 1993),
each data bit is combined with the bit shifted out of the top of the
register. In the augmented algorithm, which follows long division, the
data is shifted through the register, followed by ``width`` zero bits.
From zero the two give the same CRC; from any other value they don't.
CRC-16 of polynomial ``1021`` over the ASCII ``123456789``, from
``InitRemainder`` ``FFFF``, is ``29B1`` by the direct algorithm and
``E5CC`` by the augmented one, which is what the direct algorithm gives
from ``1D0F``.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``CRCType`` (line 3919), its ``InitRemainder`` (line
  3929, ``default="00"``), annotation (line 3931): "the initial value to
  set in the shift register before computing the CRC".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``CRCType`` (line 3730), its ``InitRemainder`` (line
  3743), without an annotation of its own; the type's annotation (lines
  3736 and 3737) says only that there may be "an initial remainder".
* XTCE 1.1 specification and schema: not addressed; the 1.1 schema's
  ``CRC`` (line 2525) has no ``InitRemainder``.
* 660.1-G-2: not addressed; 4.3.2.2.5.3, "ErrorDetectCorrect Element", p.
  4-25: "Other CRC details may need to be stored in AncillaryData."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: none yet. Planned, and not yet implemented, is
``--resolve-open crc-init``, with the resolutions ``reject`` (a CRC
whose ``InitRemainder`` isn't zero is refused, as only there do the
readings differ), ``direct-register`` (the direct algorithm, the one
tcs-xtce uses now) and ``augmented-register`` (the augmented
algorithm). See `Not implemented in the manual
<tcs-xtce.html#planned-ambiguous-21>`__.

Differences between XTCE versions that bear on it: `1112-102
<xtce-version-differences.html#v1112-102>`__, `1213-032
<xtce-version-differences.html#v1213-032>`__.
