96. .. _reading-undefined-96:

    **A value outside a spline that doesn't extrapolate** (`undefined
    96`_). Decoding fails with ``Calibration`` for a raw value outside
    the points of a spline whose ``extrapolate`` is false, as tcs-xtce
    always has, and so does encoding an engineering value that only such a
    raw value would give: a spline through (0, 0) and (10, 20) gives raw
    15 no value. The document is read; only such a value fails, in the
    generated Rust, C and Python and in the run-time codec.

    Why no option: the schema defines extrapolation as "the closest
    outside point and the associated interpolation" extending outside the
    points (XTCE 1.3 schema, ``SplineCalibratorType``'s ``extrapolate``,
    line 2920). Giving a value outside the points the nearer end point's
    is exactly that, with a flat end segment, so a spline whose
    ``extrapolate`` is false gives such a value none. The text doesn't say
    whether having no value is an error or a value marked invalid;
    tcs-xtce fails with ``Calibration``, the one form it offers. Earlier
    versions had a ``--resolve-open`` option for the point,
    ``spline-outside``, whose default, ``runtime-error``, is what tcs-xtce
    now always does; its reading ``clamp``, which gave the nearer end
    point's value, is gone, as it extrapolated where the document says
    not to. Yamcs extends the first or last segment whatever
    ``extrapolate`` says (see `Issues with other XTCE implementations
    <xtce-implementation-issues.html#yamcs>`__).
