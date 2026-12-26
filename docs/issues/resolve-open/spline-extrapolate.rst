* - ``spline-extrapolate``
  - ``reject``
  - A spline calibrator with ``extrapolate`` true and a segment at an
    end that isn't flat (order 0) is refused as unsupported
    (`incomplete 8`_).
* -
  - ``end-segment``
  - Below the first point and above the last, the interpolation of the
    segment at that end is extended. It was the default before 1.0;
    ``tcsxtce-0`` takes it. Source: the schema's "the closest outside
    point and the associated interpolation" (XTCE 1.3 schema, line 2920).
* -
  - ``clamp``
  - Below the first point and above the last, the value is that end
    point's calibrated value. Source: tcs-xtce's own.
