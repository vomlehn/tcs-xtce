.. _contradictory 16:

Contradictory 16: ``RepeatEntry`` ``Offset``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

XTCE 1.3's schema says the offset between repeats defaults to 0,
contiguous. The Element Description says an ``offsetSizeInBits`` gives
the offset and defaults to one; XTCE 1.2 and 1.3 have no such attribute.
XTCE 1.1 had one, on ``Offset``, with a default of 1, without saying what
it measures.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``RepeatType`` (line 5549), its annotation (line
  5551): "The Offset default is 0 when not specified"; its ``Offset``
  (lines 5559 and 5561): "The default is 0, which is contiguous", and
  "Empty offset after the last repeat count is not implicitly reserved".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``RepeatType``'s ``Offset`` (line 5204), with no
  annotation or default.
* XTCE 1.1 specification: not addressed in its text; A.2 "Schema Text",
  p. 73, reprints the ``offsetSizeInBits`` attribute.
* XTCE 1.1 schema: ``RepeatType``'s ``Offset`` (lines 2923 and 2925):
  "Indicates the distance between repeating entries", with
  ``offsetSizeInBits`` (line 2930) ``default="1"``.
* 660.1-G-2: 4.3.4.8.10.3.1, "General" (of "RepeatEntry"), p. 4-148: "The
  optional offsetSizeInBits specifies the offset between repeats
  (defaults to one)."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 16 in the manual
<tcs-xtce.html#reading-contradictory-16>`__.

Why no option: an XTCE 1.3 document's ``Offset`` has the default its schema
states, 0, with no space reserved after the last repeat (lines 5551 and 5561);
the ``offsetSizeInBits`` with a default of 1 that the Element Description
describes is XTCE 1.1's, and matters only for XTCE 1.1 documents.

Differences between XTCE versions that bear on it: `1112-410
<xtce-version-differences.html#v1112-410>`__, `1112-412
<xtce-version-differences.html#v1112-412>`__, `1213-082
<xtce-version-differences.html#v1213-082>`__.
