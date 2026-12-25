27. .. _reading-undefined-27:

    **Checks on a transformed container** (`undefined 27`_). tcs-xtce: the
    bytes before the transform, its entries (``--resolve-open
    transform-check:before``, the default, as tcs-xtce has always read
    it); ``transform-check:reject`` rejects such a check. It holds for a
    packet, an included container and each copy of a repeated one alike
    (see `reading-undefined-31`_ for the copies). A base container's check
    inside a derived container whose transform covers the whole container
    (``derived-transform-span:whole-container``,
    `reading-undefined-160`_) is such a check too; no new point arises.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open transform-check:reject``); the reading above
    is ``transform-check:before``, which ``transform-check:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too.
