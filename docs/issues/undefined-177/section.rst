.. _undefined 177:

Undefined 177: A repeated entry located back from an end
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A location from the container's end (``containerEnd``) or from the next
entry (``nextEntry``) gives the end of its entry, not its start, as the
schema's ``ReferenceLocationType`` says. An entry with a ``RepeatEntry``
whose count may be above 1 appears more than once, each copy ``Offset``
bits after the one before it. Nothing says which end such a location
gives: that of the last copy, so that the copies, with the gaps between
them, end there together, or that of the first, the others following it
forward. The two put the copies in different bits whenever there is
more than one. ``RepeatType``'s note that the gap after the last copy
isn't reserved bears on where the entry after the run starts, not on
which copy the location places.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ReferenceLocationType`` (lines 828 and 830): "If
  going backwards (containerEnd and nextEntry) then, the location refers
  to the end of the entry"; ``SequenceEntryType``'s ``RepeatEntry`` (line
  682), its annotation: the same entry "is reported more than once in the
  container"; ``RepeatType`` (line 5549), its ``Offset`` the bits between
  repeats (line 5561).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``ReferenceLocationType`` (lines 791 and
  793), ``RepeatEntry`` (line 645) and ``RepeatType`` (line 5194).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: the same annotation on ``referenceLocation`` (line
  370); ``RepeatEntry`` (line 385) and ``RepeatType`` (line 2913).
* 660.1-G-2: 4.3.4.8.10.2.2, "referenceLocation Attribute", p. 4-148,
  makes the use of ``containerEnd`` and ``nextEntry`` depend on "a known
  fixed size or range", saying nothing of repeated entries; 5.3.5, "In
  Combination", p. 5-8, processes an entry's ``RepeatEntry`` before its
  location and says "Any RepeatEntry should be treated as a single unit",
  which settles the point (see the reading).
* 660.0-B-2: through Annex A, the XTCE 1.2 schema (not addressed).

tcs-xtce's reading: `undefined 177 in the manual
<tcs-xtce.html#reading-undefined-177>`__.
