.. _undefined 180:

Undefined 180: Whether an XTCE 1.2 string type's characterWidth limits its characters
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An XTCE 1.2 string type may give a ``characterWidth`` of 8 or 16, and the
XTCE 1.2 schema says nothing of what it does. The Element Description
reads it as the number of bits of each character the type supports, a
type without one holding any Unicode character, which makes it a limit
on the characters a value may hold. XTCE 1.3's schema, which adds a
width of 32, calls it a hint about the size of the engineering value an
implementation keeps, which limits nothing; that settles the point for
XTCE 1.3 documents only, as a later version's annotation doesn't say
what an earlier version's document meant.

The two readings differ only where the type's encoding can code a
character whose code point needs more bits than the width: under a
width of 8, a ``Windows-1252`` string (whose 0x80 is U+20AC, the euro
sign) or any UTF encoding; under 16, any UTF encoding, which codes
characters up to U+10FFFF, UTF-16 in two 16-bit units for one beyond
U+FFFF. A ``US-ASCII`` or ``ISO-8859-1`` string fits a width of 8, and
any but a UTF encoding fits 16. A type without a ``StringDataEncoding``
of its own has values that may hold any character.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``StringArgumentType``'s and ``StringParameterType``'s
  ``characterWidth`` (lines 3734 and 3765), each annotated as an optional
  hint about the size of the engineering type to use; its
  ``CharacterWidthType`` (line 3885), 8, 16 or 32.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``ArgumentStringDataType``'s and ``StringDataType``'s
  ``characterWidth`` (lines 3581 and 3608), with no annotation; its
  ``CharacterWidthType`` (line 3724), 8 or 16, with none either; the
  encodings, ``StringEncodingType``, used by
  ``ArgumentStringDataEncodingType`` and ``StringDataEncodingType``
  (lines 4083 and 4109), ``UTF-8`` by default.
* 660.1-G-2: 4.3.2.4.2.5, "CharacterWidth Attribute", p. 4-69: without
  one, the type holds all of Unicode; with one, it gives the bits
  supported.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 180 in the manual
<tcs-xtce.html#reading-undefined-180>`__.

Differences between XTCE versions that bear on it: `1213-069
<xtce-version-differences.html#v1213-069>`__ and `1213-070
<xtce-version-differences.html#v1213-070>`__.
