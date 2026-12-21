76. .. _reading-undefined-76:

    **An indirect entry that chooses a checksum field** (`undefined 76`_).
    tcs-xtce refuses it (``--resolve-open indirect-checksum:reject``, its
    only resolution), naming the issue: no reading is reasonable, as the
    check would cover a packet whose layout only the selector, decoded
    first, gives, and nothing says when it is computed.
