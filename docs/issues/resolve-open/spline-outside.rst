* - ``spline-outside``
  - ``runtime-error``
  - Decoding fails with ``Calibration`` for a raw value outside the
    points of a spline whose ``extrapolate`` is false, and so does
    encoding one (`undefined 96`_). There is no ``reject``, as only
    such a value relies on the point (see `reading-undefined-96`_).
    Source: tcs-xtce's own.
* -
  - ``clamp``
  - Such a raw value takes the calibrated value of the nearer end
    point. Source: tcs-xtce's own.
