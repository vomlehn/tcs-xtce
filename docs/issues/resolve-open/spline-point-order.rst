* - ``spline-point-order``
  - ``reject``
  - A spline calibrator whose points aren't in increasing order of raw
    value, as the document gives them, is refused as unsupported
    (`undefined 118`_).
* -
  - ``sort``
  - The points are sorted by raw value, each point's ``order`` moving
    with it; two at one raw value are refused as unsupported. It was
    the default before 1.0; ``tcsxtce-0`` takes it. Source: tcs-xtce's
    own.
* -
  - ``step``
  - The points are sorted so, and of two at one raw value the later in
    the document applies from that value on, in a spline of order 0 or
    1 throughout, not at an end where a value outside the points is
    given. Source: tcs-xtce's own.
* -
  - ``step-above``
  - The points are sorted so, and of two at one raw value the earlier
    in the document gives the value at it, the later applying only
    above it, with ``step``'s limits; two at the lowest raw value are
    refused as unsupported. ``--match-implementation
    spline-point-order:yamcs`` gives it too. Source: Yamcs.
