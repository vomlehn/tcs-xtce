.. _contradictory 20:

Contradictory 20: Segment ``order``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The segment entries' annotations say the first segment has
``order="0"``, but ``order`` is a positive integer, at least 1; the
Element Description's example numbers from 0. Nor is it said whether the
first part is the most significant.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``StreamSegmentEntryType`` (lines 754 and 756),
  ``ParameterSegmentRefEntryType`` (lines 629 and 631) and
  ``ContainerSegmentRefEntryType`` (lines 506 and 508): "the first segment
  order="0""; their ``order`` attributes (lines 761, 636 and 513) are
  ``PositiveLongType``, whose ``minInclusive`` is 1 (lines 6331 and 6336);
  likewise the ``Argument...Segment...`` types' ``order`` (lines 328, 387
  and 399).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``StreamSegmentEntryType`` (lines 717, 719
  and 724), ``ParameterSegmentRefEntryType`` (lines 592, 594 and 599),
  ``ContainerSegmentRefEntryType`` (lines 469, 471 and 476),
  ``PositiveLongType`` (line 5898).
* XTCE 1.1 specification: not addressed in its text; A.2 "Schema Text",
  pp. 28 and 29, reprints the annotations.
* XTCE 1.1 schema: the same annotations, with ``order`` a
  ``positiveInteger``: ``ParameterSegmentRefEntryType`` (lines 478, 480
  and 485), ``ContainerSegmentRefEntryType`` (lines 500, 502 and 507),
  ``StreamSegmentEntryType`` (lines 512, 514 and 519).
* 660.1-G-2: 4.3.4.8.7, "StreamSegmentRefEntry", p. 4-144:
  ``streamRef="VID_FRAME_22of1024" order="21"``, numbering from 0;
  4.3.4.8.6, "ContainerSegmentRefEntry", p. 4-144: "The optional order
  attribute can be used to mark the order of the segments", without a
  first value.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 20 in the manual
<tcs-xtce.html#reading-contradictory-20>`__.

Differences between XTCE versions that bear on it: `1112-418
<xtce-version-differences.html#v1112-418>`__, `1112-429
<xtce-version-differences.html#v1112-429>`__, `1112-492
<xtce-version-differences.html#v1112-492>`__, `1112-504
<xtce-version-differences.html#v1112-504>`__, `1112-505
<xtce-version-differences.html#v1112-505>`__.
