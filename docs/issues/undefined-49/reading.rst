49. .. _reading-undefined-49:

    **Comparing floats** (`undefined 49`_). tcs-xtce compares the decoded
    value, as a double, with the value written, as a double, so a 32-bit
    float never equals ``0.1``; ``--resolve-open float-compare:encoded``
    rounds the value written to the field's precision first.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open float-compare:reject``); the reading above is
    ``float-compare:double``, which ``float-compare:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too.
