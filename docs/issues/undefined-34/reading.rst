34. .. _reading-undefined-34:

    **Comparing a value that may be absent** (`undefined 34`_). By
    default tcs-xtce refuses a comparison of a value that may be absent,
    with a constant or with another value of the packet, as unsupported
    (``--resolve-open absent-compare:reject``), naming the issue.
    ``absent-compare:absent-lowest`` compares as C++'s ``std::optional`` does,
    an absent value below any value and equal to another absent one, and
    ``absent-compare:false`` makes any such comparison false, as SQL's
    ``NULL`` does, ``!=`` too. Under either, the raw text of a boolean
    that may be absent isn't compared with another value. Both are
    tcs-xtce's own readings, after those languages.
    ``absent-compare:tcsxtce-0`` and ``all:tcsxtce-0`` read a comparison
    with a constant as ``absent-lowest`` does, and refuse one with another
    value, as tcs-xtce 0 did.
