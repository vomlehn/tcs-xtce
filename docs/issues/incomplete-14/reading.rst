14. .. _reading-incomplete-14:

    **A minimumIntegerDigits of 0** (`incomplete 14`_). By default
    tcs-xtce refuses as unsupported a type whose ``NumberFormat`` has a
    ``minimumIntegerDigits`` of 0 and whose values can have a zero
    integer part (``--resolve-open number-format-no-integer:reject``).
    Under ``bare-fraction`` such a value shows no integer digit, so that
    0.5 is ``.5`` and -0.5 ``-.5``, and zero itself shows as ``0``, so
    that its text is never empty. Scientific notation with a
    ``minimumIntegerDigits`` of 0 isn't supported under either. The
    reading is tcs-xtce's own, applied alike in the generated Rust, C
    and Python and in the run-time codec.
