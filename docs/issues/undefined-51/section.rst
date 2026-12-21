.. _undefined 51:

Undefined 51: The CRC's ``direction``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

XTCE 1.3 gives ``CRCType`` a ``direction``, a ``BitOrderType`` that
defaults to ``mostSignificantBitFirst``: "The direction to perform the CRC
calculation." It says nothing of how that relates to ``reflectData``,
which the same type's annotation says reverses "the bit order in the
incoming data", nor to ``reflectRemainder`` or to the bit order of the
data covered. ``direction="leastSignificantBitFirst"`` and
``reflectData="true"`` may be two ways of saying the same thing, may
combine (and cancel), or one may override the other. See also
`ambiguous 11`_, on what ``reflectData`` reflects.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``CRCType`` (line 3919), its annotation (line 3921):
  "reflectData and reflectRemainder may also be specified to reverse the
  bit order in the incoming data and/or the result."; ``reflectData``
  (lines 3945 and 3947): "Endianness of the input data, true=little,
  false=big."; ``reflectRemainder`` (lines 3950 and 3952); ``direction``
  (line 3955), ``type="xtce:BitOrderType"
  default="mostSignificantBitFirst"``, its annotation (line 3957): "The
  direction to perform the CRC calculation."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: not addressed; ``CRCType`` (line 3730) has the same
  type annotation (lines 3732 to 3738), ``reflectData`` and
  ``reflectRemainder`` (lines 3747 and 3748), but no ``direction``.
* XTCE 1.1 specification: not addressed; Annex A.2, Schema Text, p. 66,
  has the 1.1 ``CRC`` element, without reflections or a direction.
* XTCE 1.1 schema: not addressed; ``ErrorDetectCorrectType``'s ``CRC``
  (line 2525) has only a ``Polynomial``, ``bitsFromReference`` and
  ``reference``.
* 660.1-G-2: not addressed; 4.3.2.2.5.3, ErrorDetectCorrect Element, p.
  4-25, gives the CRC only "the offset (bitsFromReference) and the
  reference (start or end), then the polynomial itself", and "Other CRC
  details may need to be stored in AncillaryData."
* 660.0-B-2: not addressed; its schema, XTCE 1.2's, has no
  ``direction``.

tcs-xtce's reading: `undefined 51 in the manual
<tcs-xtce.html#reading-undefined-51>`__.

Differences between XTCE versions that bear on it: `1213-024
<xtce-version-differences.html#v1213-024>`__.
