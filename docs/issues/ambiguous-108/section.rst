.. _ambiguous 108:

Ambiguous 108: What a NUL is in UTF-16 and UTF-32
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Where a fixed-size string ends at its first NUL, as the schema's
default ``TerminationChar`` would make it (`contradictory 73`_), the
documents give that NUL as one byte, ``00``. In US-ASCII, the ISO and
Windows single-byte sets and UTF-8 a zero byte is the NUL character, and
every reading agrees. In UTF-16 a character is two bytes or four, and in
UTF-32 four, and most characters have a zero byte in them: ``A`` is
``00 41`` in UTF-16BE. The one-byte ``00`` there can be read as a zero
byte wherever it falls, which would end ``A`` before it starts, or as
the NUL character, U+0000, which is a zero code unit: two zero bytes in
UTF-16 and four in UTF-32, starting where a code unit starts. The
documents say only that the terminator is "null (00)", and give no rule
for a character set whose characters are wider than a byte, though the
Element Description's own example of a ``TerminationChar`` is the two
bytes ``0000``.

It is ambiguous rather than incomplete: the documents do give one rule
for every character set, a terminator of ``00``, and the issue is
which of two things that rule means in a wider one. No other tool
surveyed reads a single zero byte as the end of a UTF-16 or UTF-32
string.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.1, "ParameterTypeSet",
  p. 7, names UTF-8 and UTF-16 and a termination character, and nothing
  of how the two combine.
* XTCE 1.3 schema: ``SizeInBitsType``'s ``TerminationChar`` (line
  4238), of type ``hexBinary`` with ``default="00"``, whose annotation
  calls ``00`` null, "the default"; the ``Variable`` size's
  ``TerminationChar``\ s (lines 4279 and 4321), the same;
  ``StringEncodingType`` (line 4386), which lists UTF-16, UTF-16LE,
  UTF-16BE, UTF-32, UTF-32LE and UTF-32BE (lines 4395 to 4420).
* XTCE 1.2 specification: not addressed; 6.1.2.1, p. 7, as in 1.3.
* XTCE 1.2 schema: the same: ``TerminationChar`` (lines 3985, 4019 and
  4053), and ``StringEncodingType`` (line 4117), its UTF-16 and UTF-32
  values at lines 4126 to 4151.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``TerminationChar`` (line 2253), with no default; its
  annotation says such a string usually ends at a null character. Its
  encodings are UTF-8 and UTF-16 (lines 2274 and 2275).
* 660.1-G-2: 4.3.2.2.5.5.2, "encoding Attribute", p. 4-28, lists the
  UTF-16 and UTF-32 encodings; 4.3.2.2.5.5.5,
  "SizeInBits/TerminationChar Element", p. 4-29, whose example
  terminator is the two bytes ``0000``, with nothing said of its
  character set.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

Settled: the annotation's "null" names a character, and reading it as a
byte found anywhere would make the default terminator unusable in
UTF-16 and UTF-32, which the same schema offers; the Element
Description's own example is ``0000``. tcs-xtce reads the NUL as a whole
zero code unit, with no option.

tcs-xtce's reading: `ambiguous 108 in the manual
<tcs-xtce.html#reading-ambiguous-108>`__.
