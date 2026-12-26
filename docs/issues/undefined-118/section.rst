.. _undefined 118:

Undefined 118: Spline points out of raw order, or two at one raw value
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A spline calibrator lists its points one by one, each with a raw value,
a calibrated value and an optional ``order`` of its own. Nothing asks
for the points to be given in increasing order of raw value, nor
forbids two at one raw value. A spline written out of order may be
sorted first, but then nothing says whether a point's own ``order``
goes with it or stays with the segment at its place in the list; and
two points at one raw value give that raw value two calibrated values,
which may be read as a step, the later point applying from there on,
or the earlier point giving the value at that raw value and the later
applying only above it, or as no reading at all.

Yamcs (checked at 5.14.2) sorts the points by raw value, keeping two
at one raw value in their order in the document (the
``SplineCalibrator`` constructor), and so takes the second of those
readings: ``SplineCalibratorProc.calibrate`` draws, for each raw value,
the line to the first point whose raw value is at least it from the
point before that one. Where the two lowest points share a raw value,
it draws a line between them for that raw value and every one below
it, and gets no number; and likewise above the two highest where they
share one. It reads no point's ``order`` (see `Issues with other XTCE
implementations <xtce-implementation-issues.html#yamcs>`__).

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``SplineCalibratorType`` (line 2900), whose
  ``SplinePoint`` (line 2907) is a list of at least two with no
  constraint on its order or its raw values; ``SplinePointType`` (line
  5591), its ``order`` (line 5595), which "may be used to override the
  interpolation order for this point", and its ``raw`` (line 5600), a
  ``double``.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same: ``SplineCalibratorType`` (lines 2757 and
  2764) and ``SplinePointType`` (lines 5236, 5240 and 5245).
* XTCE 1.1 specification: not addressed; A.2, "Schema Text", pp. 50 and
  73, reprints the 1.1 schema's elements.
* XTCE 1.1 schema: ``SplineCalibrator``'s ``SplinePoint`` (line 1587),
  at least two, and ``SplinePointType`` (line 2937), its ``raw``
  (line 2942), with no constraint on either.
* 660.1-G-2: 4.3.2.2.6.2.6.1, "SplinePoint", pp. 4-41 and 4-42: each
  point maps a raw value to a calibrated value, its examples in
  increasing raw order, nothing on the order required; 4.3.2.2.6.2.6.2,
  "SplinePoint--order Attribute", p. 4-42.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 118 in the manual
<tcs-xtce.html#reading-undefined-118>`__.
