25. .. _reading-contradictory-25:

    **Inheriting a** ``CommandContainer`` (`contradictory 25`_). tcs-xtce:
    a meta-command without a ``CommandContainer`` has its base's, and a
    ``CommandContainer`` without a ``BaseContainer`` doesn't extend the
    base's container, as the Element Description says;
    ``--resolve-open command-container-base:extend`` makes it extend it, as
    Yamcs reads it.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open command-container-base:reject``); the reading
    above is ``command-container-base:no-extend``, which
    ``command-container-base:tcsxtce-0`` and ``all:tcsxtce-0`` give too.
