8. .. _reading-incomplete-8:

   **Extrapolating a spline** (`incomplete 8`_). A spline calibrator
   with ``extrapolate`` true calibrates a raw value below its first point
   or above its last by extending the interpolation of the segment at
   that end: a straight line for order 1, the segment's polynomial for a
   higher order, and the end point's value for a flat segment (order 0).
   A spline of order 1 through (0, 0) and (10, 20) gives raw 15 the
   value 30 and raw -5 the value -10, and encoding 30 finds raw 15. With
   ``extrapolate`` false, a value outside the points has none
   (`reading-undefined-96`_).

   Why no option: the schema says extrapolation lets "the closest
   outside point and the associated interpolation" extend outside the
   points (XTCE 1.3 schema, ``SplineCalibratorType``'s ``extrapolate``,
   line 2920; XTCE 1.2 schema, line 2777): the interpolation extends, not
   the point's value alone, and on both sides, as the calibrator's own
   annotation says its values are "interpolated and/or extrapolated"
   (line 2902) and the Element Description speaks of "the end points"
   (660.1-G-2, 4.3.2.2.6.2.5, p. 4-41). Earlier versions had a
   ``--resolve-open`` option for the point, ``spline-extrapolate``,
   which refused such a spline by default; its reading ``end-segment``,
   tcs-xtce 0's, is what tcs-xtce now always does, and its reading
   ``clamp``, which gave the end point's value, is gone, as it extended
   the point without its interpolation.
