* - ``spline-order``
  - ``reject``
  - A spline calibrator with a segment of order above 1, or whose
    points' orders differ, is refused as unsupported (`ambiguous 6`_).
* -
  - ``per-segment``
  - Each segment is the polynomial of its order through its first
    point and those after it (or as many before it as the end of the
    points needs), and a point's own ``order`` covers the segment that
    starts at it. It was the default before 1.0; ``tcsxtce-0`` takes
    it. Source: tcs-xtce's own.
