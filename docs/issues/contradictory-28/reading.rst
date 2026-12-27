28. .. _reading-contradictory-28:

    **Instance 0** (`contradictory 28`_). tcs-xtce: the value decoded last
    before the reference; ``--resolve-open instance-zero:first-in-packet`` takes
    the first in the packet, as the schema says. The value a store keeps
    for a parameter the packet holds more than once is the one instance 0
    is: under ``instance-zero:last`` the last entry of it the packet
    holds, an entry left out giving way to the one before it; under
    ``instance-zero:first-in-packet`` the first, one left out giving way
    to the one after it. A meta-command's container keeps the first
    entry of an argument, as an argument has no instances.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open instance-zero:reject``); the reading above is
    ``instance-zero:last``, which ``instance-zero:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too. Under ``instance-zero:reject`` a document
    with such a parameter is read where nothing relies on its instance 0,
    and the store keeps the first value in the packet.
