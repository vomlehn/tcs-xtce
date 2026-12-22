8. .. _reading-incomplete-8:

   **Extrapolating a spline** (`incomplete 8`_). A spline calibrator's
   ``extrapolate`` lets a raw value outside its points be calibrated, but
   neither the schema ("Extrapolation allows the closest outside point
   and the associated interpolation to extend outside of the range of
   the points", XTCE 1.3 schema, ``SplineCalibratorType``, line 2920) nor
   the Element Description ("the values after the end points ... will be
   extrapolated", 660.1-G-2, 4.3.2.2.6.2.5, p. 4-41) says fully what the
   value then is: whether a value below the first point, not "after" an
   end point, extrapolates too, and whether the end segment's line
   extends or the end point's value holds. Under ``--resolve-open
   spline-extrapolate:end-segment``, tcs-xtce 0's reading, a value below
   the first point or above the last extends the interpolation of the
   segment at that end: a straight line for order 1, and the segment's
   polynomial for a higher order. Under ``spline-extrapolate:clamp`` it
   takes the calibrated value of the nearer end point, and encoding
   refuses an engineering value outside the points' with
   ``Calibration``, as without ``extrapolate``. The two agree where the
   segment at each end is flat (order 0), which keeps its point's value
   either way.

   By default tcs-xtce refuses as unsupported a spline with
   ``extrapolate`` true and a segment at an end that isn't flat
   (``--resolve-open spline-extrapolate:reject``), whether or not its
   encoding can hold a raw value outside the points. The reading of
   tcs-xtce 0 is ``spline-extrapolate:end-segment``, which
   ``spline-extrapolate:tcsxtce-0`` and ``all:tcsxtce-0`` give too.
   What a value outside the points is when ``extrapolate`` is false is
   left open too; tcs-xtce refuses it with ``Calibration``, as it did
   before, under every reading here.
