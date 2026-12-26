31. .. _reading-incomplete-31:

    **The raw value of a parameter without a data encoding**
    (`incomplete 31`_). By default tcs-xtce refuses as unsupported a
    comparison or condition that reads the raw value
    (``useCalibratedValue="false"``) of a parameter whose type, or the
    member or element of it the reference names, has no data encoding
    (``--resolve-open raw-no-encoding:reject``), saying that such a value
    has no raw value: compare its calibrated value instead, which
    ``useCalibratedValue`` gives by default, give the type a data
    encoding, or choose the other reading.

    ``--resolve-open raw-no-encoding:calibrated-as-raw`` takes the raw
    value to be the calibrated value: with no data encoding nothing
    converts between them, so the comparison compares the calibrated
    value, and its ``value`` is read as a calibrated comparison's is.
    This reading is tcs-xtce's own, as no XTCE document says what the
    raw value of such a parameter is; it is not the default, since a
    document that asks for a raw value where there is none may mean
    something else.
