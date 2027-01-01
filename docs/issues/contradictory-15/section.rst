.. _contradictory 15:

Contradictory 15: ``RepeatEntry`` ``Count``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

XTCE 1.3's schema says the count is the number of appearances, 1 being
no repetition, and must be positive. The Element Description says it is
the number of repeats after the first, so a count of 1 gives two entries,
and allows a count of 0. The readings give different bits for every
count. XTCE 1.1 and 1.2 say only "repeated X times, where X is the
Count", which fits either.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``RepeatType`` (line 5549), its annotation (line
  5551): "A Count of 1 indicates no repetition"; its ``Count`` (lines 5554
  and 5556): "The value must be positive where 1 is the same as not
  specifying a RepeatEntry element at all." ``ArgumentRepeatType``'s
  ``Count`` (lines 5571 and 5573) still says "the count of repeated
  structures".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``RepeatType`` (lines 5194 and 5196): "Hold a
  structure that can be repeated X times, where X is the Count"; its
  ``Count`` (lines 5199 and 5201): "the count of repeated structures".
* XTCE 1.1 specification: not addressed in its text; A.2 "Schema Text",
  p. 73, reprints ``RepeatType``.
* XTCE 1.1 schema: as XTCE 1.2, ``RepeatType`` (lines 2913 and 2915), its
  ``Count`` (lines 2918 and 2920).
* 660.1-G-2: 4.3.4.8.10.3.2, "Count Element", p. 4-148: "If the count is
  one, the entry repeats one time, resulting in two entries"; 5.3.3,
  "RepeatEntry", p. 5-8: "A RepeatEntry is defined as the original entry
  + (the original entry × repeat count). A RepeatEntry of '0' is the same
  as an entry without RepeatEntry".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

Why no option for XTCE 1.3: its schema, XTCE's normative part (XTCE 1.3,
clause 2, p. 1, and 6.3, p. 16), makes the count the number of entries;
the Element Description conflicts with it. XTCE 1.2's text fits both
readings, so the point stays open for XTCE 1.2 documents.

tcs-xtce's reading: `contradictory 15 in the manual
<tcs-xtce.html#reading-contradictory-15>`__.

Differences between XTCE versions that bear on it: `1213-080
<xtce-version-differences.html#v1213-080>`__, `1213-081
<xtce-version-differences.html#v1213-081>`__.
