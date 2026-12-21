.. _ambiguous 20:

Ambiguous 20: Which bits of a container a segment holds
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description says of a ``ContainerSegmentRefEntry`` that "The
segment size is determined by reducing from the end of the referenced
container". That reads two ways: each segment holds the next bits of the
container from its start, and what is left at its end is the last, short
segment; or the segments are counted back from the container's end, so
that one holds its last bits and a short one, if any, its first. The
schema's annotation assumes "the first part of a container is first",
which says in what order segments come, not which bits of the container
a segment of a given ``order`` holds.

The two differ only in putting a container back together from its
segments, and there only when the segments add up to more than the
container, so that one of them holds fewer bits than its ``sizeInBits``:
the last by the first reading, the first by the second. Where they add
up to exactly its size, both give each segment the same bits.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ContainerSegmentRefEntryType`` (line 506), its
  annotation (line 508): "An entry that is only a portion of a container
  indicating that the entire container must be assembled from other
  container segments. It is assumed that container segments happen
  sequentially in time, that is the first part of a container is
  first"; its ``sizeInBits`` (line 513).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``ContainerSegmentRefEntryType`` (lines 469
  and 471).
* XTCE 1.1 specification: not addressed; A.2, "Schema Text", pp. 28 and
  29, reprints the annotation.
* XTCE 1.1 schema: the same, ``ContainerSegmentRefEntryType`` (lines 500
  and 502).
* 660.1-G-2: 4.3.4.8.6, "ContainerSegmentRefEntry", p. 4-143: "The
  segment size is determined by reducing from the end of the referenced
  container. If the referenced container's size underflows the specified
  segment, an error or warning should be produced."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 20 in the manual
<tcs-xtce.html#reading-ambiguous-20>`__.
