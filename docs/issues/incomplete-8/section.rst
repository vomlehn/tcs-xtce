.. _incomplete 8:

Incomplete 8: Extrapolating a spline
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A spline calibrator with ``extrapolate`` true calibrates a raw value
outside its points, but what it gives there is only partly said. The
schema says the closest point and its interpolation "extend outside of
the range of the points", which reads as the end segment's line
extending at both ends; the Element Description says the values "after
the end points" are extrapolated, which may mean above the last point
only. Neither says whether a flat line from the end point would do
instead. Nor does either say what a value outside the points is when
``extrapolate`` is false.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``SplineCalibratorType`` (line 2900), whose
  annotation (line 2902) says its values are "interpolated and/or
  extrapolated"; its ``extrapolate`` (line 2918), whose annotation (line
  2920) says
  "Extrapolation allows the closest outside point and the associated
  interpolation to extend outside of the range of the points in the
  spline function".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotation: ``SplineCalibratorType`` (line
  2757), ``extrapolate`` (lines 2775 and 2777).
* XTCE 1.1 specification: not addressed; Annex A reprints the schema.
* XTCE 1.1 schema: ``extrapolate`` (line 1590) of the ``SplineCalibrator``
  in ``CalibratorType``, without annotation.
* 660.1-G-2: 4.3.2.2.6.2.5, "extrapolate Attribute", p. 4-41: "the
  values after the end points of the specified spline will be
  extrapolated".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `incomplete 8 in the manual
<tcs-xtce.html#reading-incomplete-8>`__.

Why no option: read closely, the schema settles it: the interpolation, not
the end point's value alone, extends outside the points, at both ends, as
the calibrator's annotation ("interpolated and/or extrapolated") and the
Element Description's "the end points", plural, agree. A flat line from the
end point would extend the point without its interpolation, so tcs-xtce
extends the end segment.
