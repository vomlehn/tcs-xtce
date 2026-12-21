118. .. _reading-undefined-118:

     **Spline points out of raw order, or two at one raw value**
     (`undefined 118`_). By default tcs-xtce refuses as unsupported a
     ``SplineCalibrator`` whose points aren't in increasing order of raw
     value as the document gives them, naming the calibrator and the two
     points where the order breaks (``--resolve-open
     spline-point-order:reject``). Under ``spline-point-order:sort``,
     tcs-xtce 0's reading, the points are sorted by raw value, each
     point's own ``order`` moving with it, and two points at one raw
     value are refused as unsupported, naming ``spline-point-order:step``;
     ``spline-point-order:tcsxtce-0`` and ``all:tcsxtce-0`` give it too.
     Under ``spline-point-order:step`` the points are sorted so, and of
     two at one raw value, the later in the document applies from that
     raw value on: points (0, 0), (10, 5), (10, 20) and (20, 30) of order
     1 give raw 9 the value 4.5 and raw 10 the value 20. Such a spline
     can't be inverted, so encoding a value through it fails with
     ``NotInvertible``. ``step`` reads such a step only in a spline whose
     segments are all of order 0 or all of order 1, and not at an end of
     the points where a raw value outside them has a value
     (``extrapolate``, or ``spline-outside:clamp``), as nothing says
     which of the two points that end is; those are refused as
     unsupported. Both readings are tcs-xtce's own, applied alike in the
     generated Rust, C and Python and in the run-time codec.
