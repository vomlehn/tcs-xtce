.. _contradictory 21:

Contradictory 21: ``idlePattern``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema says a container's idle pattern fills its unallocated space.
The Element Description says it is the pattern of the whole container
when no telemetry is received, for CCSDS idle packets.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``SequenceContainerType``'s ``idlePattern`` (lines 664
  and 666): "The idle pattern is part of any unallocated space in the
  container.  This is uncommon."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``SequenceContainerType``'s ``idlePattern``
  (lines 627 and 629).
* XTCE 1.1 specification: not addressed in its text; A.2 "Schema Text",
  p. 26, reprints the annotation.
* XTCE 1.1 schema: ``SequenceContainerType``'s annotation (lines 321 and
  323): "The idle pattern is part of any unallocated space in the
  Container"; ``idlePattern`` (line 352).
* 660.1-G-2: 4.3.4.4, "idlePattern Attribute", p. 4-135: "the expected
  container pattern when no telemetry is received. For CCSDS missions,
  this applies to special idle packets".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 21 in the manual
<tcs-xtce.html#reading-contradictory-21>`__.

The schema's text rules out leaving the unallocated bits zero, the
reading that takes the pattern for a whole idle container's: the pattern
"is part of any unallocated space in the container". The Element
Description's example, an ``IdlePacket`` derived from ``Header`` with an
empty ``EntryList`` and no ``SizeInBits`` (4.3.4.4, p. 4-135), has no
unallocated space, so it neither supports nor defeats that reading. How the
pattern is laid in the space stays open.

Differences between XTCE versions that bear on it: `1213-071
<xtce-version-differences.html#v1213-071>`__.
