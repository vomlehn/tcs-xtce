94. .. _reading-undefined-94:

    **No context and no default calibrator** (`undefined 94`_). Where an
    encoding's context calibrators don't match and it has no
    ``DefaultCalibrator``, the engineering value is the raw value, as for
    a type with no calibrator (a time's units, scale and offset still
    apply); encoding such a value sends it as it is.

    Why no option: the XTCE 1.3 schema settles it. ``ContextMatchType``
    (line 4714) says a context that doesn't match leaves the default in
    use, and the ``DefaultCalibrator`` is optional, so with none nothing
    calibrates the value. For XTCE 1.2, whose ``ContextMatchType`` lacks
    that sentence, the Green Book has contexts say when calibrations are
    active (660.1-G-2, 3.4.3.7, p. 3-16), so an inactive one calibrates
    nothing, and no text makes it an error. Earlier versions had a
    ``--resolve-open`` option, ``context-no-match``, which refused such
    an encoding by default; its reading ``raw``, tcs-xtce 0's, is what
    tcs-xtce now always does, and its reading ``runtime-error`` is gone.
    `Contradictory 13`_, a context that replaces the default with
    nothing, is near it.
