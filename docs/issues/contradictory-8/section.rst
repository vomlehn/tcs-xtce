.. _contradictory 8:

Contradictory 8: What ``SizeRangeInCharacters`` restricts
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

``SizeRangeInCharacters``'s annotation: "The size in bits may be greater
than or equal to minInclusive. It may be less than or equal to
maxInclusive." ``StringDataType``'s: "the size range in character
restricts the character set". The Element Description: it "is used to clip
the character set", with bounds ``0x00`` and ``0x7F``, which its type's
``long`` bounds don't allow in XTCE 1.2 and 1.3. It may limit a length in
characters (as its name says), a length in bits, or the code points.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``StringDataType`` (line 3742), its annotation (line
  3744): "And the size range in character restricts the character set.";
  its ``SizeRangeInCharacters`` (line 3749), annotation (line 3751): "The
  size in bits may be greater than or equal to minInclusive."; of
  ``IntegerRangeType`` (line 6132), whose ``minInclusive`` (line 6136) and
  ``maxInclusive`` (line 6141) are ``long``; ``ArgumentStringDataType``'s
  (line 3722) is unannotated.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``StringDataType`` (lines 3585 and 3587),
  ``SizeRangeInCharacters`` (lines 3592 and 3594), ``IntegerRangeType``
  (lines 5714, 5718 and 5723).
* XTCE 1.1 specification: not addressed; 7.1.2.1, Figure 7.3, p. 8, and
  A.2, "Schema Text", p. 60, show the element only.
* XTCE 1.1 schema: ``StringDataType``'s ``SizeRangeInCharacters`` (line
  2124), unannotated; ``IntegerRangeType`` (line 3082) bounds are
  ``FixedIntegerValueType`` (line 2546), which allows hexadecimal such as
  ``0x7F``.
* 660.1-G-2: 4.3.2.4.2.8, "SizeRangeInCharacters", p. 4-71: "used to clip
  the character set. The values are given as integers in hex, binary, or
  octal representation.", with the example ``minInclusive="0x00"
  maxInclusive="0x7F"``.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 8 in the manual
<tcs-xtce.html#reading-contradictory-8>`__.

Why no option: the normative texts disagree, and the Element Description
sides with ``StringDataType``'s annotation, that it restricts the
character set.
