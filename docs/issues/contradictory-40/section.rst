.. _contradictory 40:

Contradictory 40: What an ``Epoch`` may be
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description says an ``Epoch`` "is a union between xsd:date
and the string International Atomic Time", which is XTCE 1.1's
``EpochType``. XTCE 1.2 and 1.3 make it a union of a date, a date and
time, and the names ``TAI``, ``J2000``, ``UNIX`` and ``GPS``, a change
the Element Description itself lists among XTCE 1.2's ("Epoch time/date
data type updated"). Under its text, ``J2000``, ``UNIX``, ``GPS`` and a
date and time are not epochs. See also `undefined 15`_.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``EpochType`` (line 4040), its annotation (line
  4042): "Epochs may be specified as an xs date where time is implied to
  be 00:00:00, xs dateTime, or string enumeration of common epochs", and
  ``<union memberTypes="date dateTime xtce:EpochTimeEnumsType"/>`` (line
  4044); ``EpochTimeEnumsType`` (line 4436); ``ReferenceTimeType``'s
  ``Epoch`` (line 5536), with the same annotation.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``EpochType`` (lines 3804 to 3808),
  ``EpochTimeEnumsType`` (line 4167) and ``Epoch`` (line 5181).
* XTCE 1.1 specification: Annex A.2, Schema Text, p. 62, ``EpochType``:
  "Epochs may be specified as a date or TAI (which correlates to 1
  January 1958)".
* XTCE 1.1 schema: ``EpochType`` (line 2304), the same annotation (line
  2306), a union of ``date`` and the one name ``TAI`` (lines 2308 to
  2314); this is what the Element Description describes.
* 660.1-G-2: 4.3.2.4.8.6, ReferenceTime--Epoch Element, p. 4-102: "This
  schema type is a union between xsd:date and the string International
  Atomic Time (TAI, January 1, 1958)."; 2.3.1, General, p. 2-2, among
  XTCE 1.2's changes: "Epoch time/date data type updated."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 40 in the manual
<tcs-xtce.html#reading-contradictory-40>`__.

Why no option: the XTCE 1.3 schema's union (line 4044) decides for an XTCE 1.3
document; the Element Description describes XTCE 1.1's ``EpochType``, and its
own list of XTCE 1.2's changes says the type was updated (2.3.2, p. 2-2).

Differences between XTCE versions that bear on it: `1112-221
<xtce-version-differences.html#v1112-221>`__.
