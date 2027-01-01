.. _ambiguous 6:

Ambiguous 6: Spline orders above 1
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A spline calibrator's ``order`` above 1 is described three ways: "Order 2
would be quadratic and in this special case, 3 points would be required"
(``SplineCalibratorType``), "Order 2 is quadratic fit and requires at least
3 points" (``SplinePointType``), and "two: a quadratic spline" in the
Element Description. A least-squares fit, a spline and interpolation
through neighbouring points give different values between the points.
Nor is it said outright which segments a point's own ``order`` covers,
though for orders 0 and 1 the schema settles it: order 0 is flat "from the
defined point (inclusive) to the next point (exclusive)", and only the same
rule for order 1, "linear interpolation between two points", gives every
segment one order.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``SplineCalibratorType`` (line 2900), its ``order``
  (line 2913), annotation (line 2915): "Order 2 would be quadratic and in
  this special case, 3 points would be required, etc."; ``SplinePointType``
  (line 5591), its ``order`` (line 5595), annotation (line 5597): "Order 0
  is a flat line from the defined point (inclusive) to the next point
  (exclusive)", "Order 2 is quadratic fit and requires at least 3 points
  (unusual case)" and "may be used to override the interpolation order for
  this point".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotations, ``SplineCalibratorType`` (lines
  2757, 2770 and 2772) and ``SplinePointType`` (lines 5236, 5240 and 5242).
* XTCE 1.1 specification: not addressed; A.2, "Schema Text", pp. 50 and
  73, reprints the 1.1 schema's elements.
* XTCE 1.1 schema: ``SplineCalibrator``'s ``order`` (line 1589) and
  ``SplinePointType``'s (lines 2937 and 2941) are ``positiveInteger``,
  default 1, unannotated; ``SplinePointType``'s annotation (line 2939): "a
  curve may be drawn to interpolate raw to calibrated values".
* 660.1-G-2: 4.3.2.2.6.2.4, "order Attribute", p. 4-41: "two: a quadratic
  spline;" and "three: a cubic spline;"; 4.3.2.2.6.2.6.2,
  "SplinePoint--order Attribute", p. 4-42: "The order for each point can
  also be set here."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 6 in the manual
<tcs-xtce.html#reading-ambiguous-6>`__.

Partly settled: points whose orders differ among 0 and 1 have no option, as
the order-0 rule, a point's order covering the segment from it to the next
point, is the only one that gives every segment one order; tcs-xtce reads
them so. Orders above 1 stay open under ``--resolve-open spline-order``.
