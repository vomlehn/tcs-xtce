.. _undefined 87:

Undefined 87: The repeats of a segment entry with an order
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A segment entry's ``order`` attribute says which part of the value,
container or stream the segment is, and its ``RepeatEntry`` repeats the
entry. Nothing says which parts the repeats of an entry with an ``order``
are: each a part of its own, numbered up from the ``order``, or all the
same part, which then holds them one after another, nor whether the
other entries' orders leave room for them.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ParameterSegmentRefEntryType`` (line 629), its
  annotation (line 631), "if this is not the case the order of this
  parameter segment may be supplied with the order attribute where the
  first segment order="0"", and its ``order`` (line 636); the same for
  ``ContainerSegmentRefEntryType`` (lines 506, 508 and 513) and
  ``StreamSegmentEntryType`` (lines 754, 756 and 761);
  ``SequenceEntryType`` (line 672), its ``RepeatEntry`` (line 682);
  ``RepeatType`` (line 5549), "how an Entry is identically repeated".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``ParameterSegmentRefEntryType`` (line 592),
  ``SequenceEntryType`` (line 635), ``RepeatEntry`` (line 645),
  ``RepeatType`` (line 5194).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: the same, ``ParameterSegmentRefEntryType`` (line 478),
  ``SequenceEntryType`` (line 356), ``RepeatEntry`` (line 385),
  ``RepeatType`` (line 2913).
* 660.1-G-2: 4.3.4.8.6, "ContainerSegmentRefEntry", p. 4-143, and
  4.3.4.8.7, "StreamSegmentRefEntry", p. 4-144: the ``order`` attribute
  "is optional and is used to mark the order of the segments"; 4.3.4.8.4,
  "ParameterSegmentRefEntry", p. 4-141, says nothing of it;
  4.3.4.8.10.3, "RepeatEntry", pp. 4-147 and 4-148, nothing of segments.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 87 in the manual
<tcs-xtce.html#reading-undefined-87>`__.
