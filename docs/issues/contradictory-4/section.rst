.. _contradictory 4:

Contradictory 4: The character sets
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The specification's text says a string encoding "specifies the bit order,
the encoding (UTF-8 or UTF-16)"; the XTCE 1.2 and 1.3 schemas have ten
character sets, which the Element Description lists, and the schema's own
annotation on them lists seven. XTCE 1.1's text and schema agree on two.

Locations:

* XTCE 1.3 specification: 6.1.2.1, "ParameterTypeSet", p. 7:
  "StringEncoding: specifies the bit order, the encoding (UTF-8 or
  UTF-16)".
* XTCE 1.3 schema: ``StringEncodingType`` (line 4386), ten values (lines
  4391 to 4420), ``US-ASCII`` to ``UTF-32BE``; its annotation (line 4388)
  names seven, ending "UTF-16BE (Unicode Big Endian)".
* XTCE 1.2 specification: as XTCE 1.3, p. 7.
* XTCE 1.2 schema: the same, ``StringEncodingType`` (lines 4117, 4119 and
  4122 to 4151).
* XTCE 1.1 specification: 7.1.2.1, "ParameterTypeSet", p. 9, the same
  words; A.2, "Schema Text", p. 61, reprints the 1.1 schema's two.
* XTCE 1.1 schema: ``StringDataEncodingType``'s ``encoding`` (line 2271):
  ``UTF-8`` and ``UTF-16`` only (lines 2274 and 2275), agreeing with its
  text.
* 660.1-G-2: 4.3.2.2.5.5.2, "encoding Attribute", p. 4-28, and
  4.3.2.4.2.7.2, "Encoding Attribute", p. 4-70: the ten, from "US-ASCII;"
  to "UTF-32BE."
* 660.0-B-2: as XTCE 1.2, p. 17, and through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 4 in the manual
<tcs-xtce.html#reading-contradictory-4>`__.

Why no option: the XTCE 1.3 schema's enumeration (lines 4391 to 4420) is the
list of values a document may hold, and the Element Description lists the same
ten (4.3.2.2.5.5.2, p. 4-28); the text's "(UTF-8 or UTF-16)" (6.1.2.1, p. 7) is
unchanged from XTCE 1.1, whose schema had only those two.
