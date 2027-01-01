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

Why no option: the schema's defaults are what a document that leaves
the attributes out has, and the schema is XTCE's normative part (XTCE
1.3, clause 2, p. 1, and 6.3, p. 16); the Element Description's
lowercase defaults conflict with it.
