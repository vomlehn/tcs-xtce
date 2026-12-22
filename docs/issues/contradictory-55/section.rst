.. _contradictory 55:

Contradictory 55: A ``UTF-16`` example without room for its mark
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema says "With UTF-16, encoded bits must be prepended with a Byte
Order Mark", and the Element Description agrees that the mark "should be
accounted for in the size"; but its Table 4-4 example ``UTF16Type``
gives an ``encoding="UTF-16"`` string a fixed size of 176 bits,
"Length in bits is 11 characters, 16-bits per character", which leaves
no room for the 16-bit mark: the string holds 10 characters, or
overruns its size by 16 bits.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``StringEncodingType`` (line 4386), ``UTF-16`` (line
  4395), its annotation (line 4397).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``StringEncodingType`` (line 4117),
  ``UTF-16`` (lines 4126 and 4128).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: no contradiction; its ``encoding`` (line 2271) has no
  rule on a mark.
* 660.1-G-2: 4.3.2.5.2, Table 4-4, p. 4-111, ``UTF16Type`` with
  ``<xtce:FixedValue>176</xtce:FixedValue>``; against 4.3.2.4.2.7.2,
  "Encoding Attribute", p. 4-70, its note.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 55 in the manual
<tcs-xtce.html#reading-contradictory-55>`__.

Why no option: the schema (XTCE 1.3 schema, line 4397) and the Element
Description's own note (4.3.2.4.2.7.2, p. 4-70) agree that the mark is part of
the string's size; only the example miscounts.
