71. .. _reading-undefined-71:

    **A size or count from a value that isn't an integer**
    (`undefined 71`_). tcs-xtce refuses it by default (``--resolve-open
    size-value:reject``). ``size-value:whole-number`` takes a float's value, or
    an enumeration's integer value, adjusted by the ``LinearAdjustment``, and
    decoding and encoding fail with ``BadSize`` unless the result is a
    whole number from 0 to the size's largest, as for an integer. A
    float's largest size comes from its ``ValidRange``, if it has one. A
    boolean, a time, a string or binary data can't give a size under
    either. A calibrated integer gives its calibrated value, which must be
    whole, under both.
