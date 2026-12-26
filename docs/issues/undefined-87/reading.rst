87. .. _reading-undefined-87:

    **The repeats of a segment entry with an order** (`undefined 87`_).
    By default tcs-xtce refuses as unsupported a parameter's segment
    entry with an ``order`` attribute that a ``RepeatEntry`` repeats a
    fixed number of times, more than once (``--resolve-open
    segment-repeat-order:reject``), and so is such an entry of a
    container that the entry list holds the whole of, which is put back
    together (see Segments under `Supported XTCE`_). Other segments of a
    container, a stream's, and a parameter's under an ``IncludeCondition``
    or repeated a number of times another value gives, are fields of
    their own, which the ``order`` only names, so the readings don't
    differ for them. Under
    ``segment-repeat-order:count-up``, tcs-xtce 0's reading, an
    ``order`` of N numbers the entry's first repeat, and the rest are
    N + 1 and on, so no other entry of the value may have those orders;
    ``segment-repeat-order:tcsxtce-0`` and ``all:tcsxtce-0`` give it
    too. Under ``segment-repeat-order:same`` every repeat is the part
    numbered N, the repeats one after another in the order the packet
    holds them, so another entry may have the order N + 1. Both are
    tcs-xtce's own readings; the fields are named N, N + 1 and on under
    either.
