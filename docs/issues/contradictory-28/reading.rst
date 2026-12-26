28. .. _reading-contradictory-28:

    **Instance 0** (`contradictory 28`_). tcs-xtce: the value decoded last
    before the reference; ``--resolve-open instance-zero:first-in-packet`` takes
    the first in the packet, as the schema says.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open instance-zero:reject``); the reading above is
    ``instance-zero:last``, which ``instance-zero:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too.
