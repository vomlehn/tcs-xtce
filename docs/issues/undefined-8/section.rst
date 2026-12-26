.. _undefined 8:

Undefined 8: Overlapping entries
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A negative ``previousEntry`` offset "overlaps the previous entry", and
negative ``containerStart`` and ``containerEnd`` locations, outside the
container, "are implementation dependent - these should be flagged as
likely errors". Nothing says which entry's bits win where entries overlap.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``LocationInContainerInBitsType`` (lines 585 and 587):
  "Negative container start bits are before the container and are
  implementation dependent - these should be flagged as likely errors",
  the same for "Negative container end addresses", and "a value of
  negative 1 (-1) means it overlaps the previous entry by one bit".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotation, ``LocationInContainerInBitsType``
  (lines 548 and 550), with en dashes for the hyphens.
* XTCE 1.1 specification: not addressed; Annex A, p. 26, ``referenceLocation``
  describes the four anchors only.
* XTCE 1.1 schema: not addressed; ``SequenceEntryType``'s
  ``referenceLocation`` (line 368) describes the anchors, not negative
  values or overlap.
* 660.1-G-2: not addressed; 4.3.4.8.10.2.2, "referenceLocation
  Attribute", pp. 4-147 to 4-148, lists the anchors only.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 8 in the manual
<tcs-xtce.html#reading-undefined-8>`__.
