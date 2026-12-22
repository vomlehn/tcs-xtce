96. .. _reading-undefined-96:

    **A value outside a spline that doesn't extrapolate** (`undefined
    96`_). Under ``--resolve-open spline-outside:runtime-error``, the
    default, decoding fails with ``Calibration`` for a raw value outside
    the points of a spline whose ``extrapolate`` is false, as tcs-xtce
    always has, and so does encoding an engineering value that only such a
    raw value would give. Under ``spline-outside:clamp`` such a raw value
    takes the calibrated value of the nearer end point; encoding is as
    under ``runtime-error``, the end point's raw value giving its own
    calibrated value. A spline through (0, 0) and (10, 20) gives the raw
    value 15 no value under one, and 20 under the other. Both readings are
    tcs-xtce's own, applied alike in the generated Rust, C and Python and
    in the run-time codec.

    Refusing the document isn't offered, so ``spline-outside`` has no
    ``reject``, an exception the user approved to the rule that the most
    restrictive reading is the default: a spline that doesn't extrapolate
    is the common case, and only a value outside its points relies on the
    point, which the default refuses when it comes. Yamcs extends the
    first or last segment whatever ``extrapolate`` says (see `Issues with
    other XTCE implementations <xtce-implementation-issues.html#yamcs>`__).
