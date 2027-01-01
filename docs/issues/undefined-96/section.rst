.. _undefined 96:

Undefined 96: A value outside a spline that doesn't extrapolate
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A spline calibrator's ``extrapolate`` is false by default, and the
documents say only what happens when it is true: the calibration then
goes on past the end points. Nothing says in so many words what a raw value
outside the points is when it is false: an error, or the nearer end point's
calibrated value. Read closely, the schema settles most of it, as its
definition of extrapolation, the closest outside point extending with its
interpolation, covers the nearer end point's value; what is left unsaid is
whether having no value is an error or a value marked invalid. Only such a
value relies on the point, not the document.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``SplineCalibratorType`` (line 2900), its
  ``extrapolate`` (line 2918), ``boolean``, default ``false``, its
  annotation (line 2920): "Extrapolation allows the closest outside point
  and the associated interpolation to extend outside of the range of the
  points in the spline function", nothing on a value outside when it is
  false.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same: ``SplineCalibratorType`` (line 2757), its
  ``extrapolate`` (line 2775) and annotation (line 2777).
* XTCE 1.1 specification: not addressed; Annex A, p. 50, the attribute,
  without annotation.
* XTCE 1.1 schema: ``SplineCalibrator``'s ``extrapolate`` (line 1590),
  default ``false``, without annotation.
* 660.1-G-2: 4.3.2.2.6.2.5, "extrapolate Attribute", p. 4-41: "If
  extrapolate is set to 'true', the values after the end points of the
  specified spline will be extrapolated", nothing on false.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 96 in the manual
<tcs-xtce.html#reading-undefined-96>`__.

Why no option: the schema's definition of extrapolation, the closest outside
point and its interpolation extending beyond the points, covers the nearer
end point's value too, so with ``extrapolate`` false a value outside the
points has none, and decoding or encoding it fails.
