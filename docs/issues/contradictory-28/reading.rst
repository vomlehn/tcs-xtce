28. .. _reading-contradictory-28:

    **Instance 0** (`contradictory 28`_). tcs-xtce: the value decoded last
    before the reference; ``--resolve-open instance-zero:first-in-packet`` takes
    the first in the packet, as the schema says. The value a run-time
    codec's store keeps for a parameter the packet holds more than once,
    an entry an ``IndirectParameterRefEntry`` chose among them, is the one
    instance 0 is: under ``instance-zero:last`` the last entry of it the
    packet holds, an entry left out giving way to the one before it;
    under ``instance-zero:first-in-packet`` the first, one left out giving
    way to the one after it. A meta-command's container keeps the first
    entry of an argument, as an argument has no instances.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open instance-zero:reject``); the reading above is
    ``instance-zero:last``, which ``instance-zero:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too. Under ``instance-zero:reject`` a document
    with such a parameter is read where nothing relies on its instance 0,
    but committing a packet that holds more than one value of it to a
    store fails, the store left as it was (``HeldTwice`` in Rust,
    ``XTCE_DYN_ERROR_SET_HELD_TWICE``, 72, in C, ``SetError`` in Python);
    a packet that holds one value of it, the others left out, commits.
