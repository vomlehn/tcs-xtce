34. .. _reading-contradictory-34:

    **A received value outside its** ``ValidRange``
    (`contradictory 34`_). tcs-xtce fails on invalid data, so decoding
    refuses one with ``OutOfRange``, as encoding always has;
    ``--resolve-open valid-range:accept`` decodes it.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open valid-range:reject``); the reading above is
    ``valid-range:runtime-error``, which ``valid-range:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too.
