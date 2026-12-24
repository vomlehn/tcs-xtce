31. .. _reading-incomplete-31:

    **The raw value of a parameter without a data encoding**
    (`incomplete 31`_). tcs-xtce refuses as unsupported a comparison or
    condition that reads the raw value (``useCalibratedValue="false"``)
    of a parameter whose type, or the member or element of it the
    reference names, has no data encoding (``--resolve-open
    raw-no-encoding:reject``, its only resolution), saying that such a
    value has no raw value: compare its calibrated value instead, which
    ``useCalibratedValue`` gives by default, or give the type a data
    encoding.

    Why no option yet: no XTCE document gives such a parameter a raw
    value, so every reading would be tcs-xtce's own, and none has been
    chosen. Until one is, the comparison is refused, and comparing the
    calibrated value says what a raw comparison of such a value could
    mean.
