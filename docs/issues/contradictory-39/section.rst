.. _contradictory 39:

Contradictory 39: The default ``oneStringValue`` and ``zeroStringValue``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description gives a boolean type's ``oneStringValue`` the
default ``true`` and its ``zeroStringValue`` the default ``false``; every
version of the schema gives ``True`` and ``False``. A string boolean
encoded with the defaults is written differently under the two.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``BooleanDataType``'s ``oneStringValue`` and
  ``zeroStringValue`` (lines 3408 and 3413), ``default="True"`` and
  ``default="False"``; the same in ``ArgumentBooleanDataType`` (lines
  3383 and 3388).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``BooleanDataType`` (lines 3255 and 3260)
  and ``ArgumentBooleanDataType`` (lines 3230 and 3235).
* XTCE 1.1 specification: 7.1.2.1, ParameterTypeSet, p. 8, Figure 7.3:
  "-oneStringValue=True" and "-zeroStringValue= False"; Annex A.2, Schema
  Text, p. 58: ``default="True"`` and ``default="False"``.
* XTCE 1.1 schema: ``BooleanDataType`` (lines 2007 and 2008),
  ``default="True"`` and ``default="False"``.
* 660.1-G-2: 4.3.2.4.7.2, oneStringValue Attribute, p. 4-98: "the string
  associated with value '1' (default is 'true')"; 4.3.2.4.7.3,
  zeroStringValue Attribute, p. 4-98: "(default is 'false')".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 39 in the manual
<tcs-xtce.html#reading-contradictory-39>`__.

Differences between XTCE versions that bear on it: `1112-301
<xtce-version-differences.html#v1112-301>`__, `1112-302
<xtce-version-differences.html#v1112-302>`__.
