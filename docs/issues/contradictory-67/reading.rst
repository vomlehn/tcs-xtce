67. .. _reading-contradictory-67:

    ``verificationProgressPercentage`` **at other stages** (`contradictory
    67`_). The attribute is an ``Interlock``'s, which tcs-xtce reports as
    data and never acts on (see Sending a command under `Supported
    XTCE`_). A ``verificationProgressPercentage`` with a stage other than
    ``queued`` or ``executing`` is reported as given, with a warning, as
    the Element Description allows (4.4.5.3.5.4, p. 4-174, whose example
    pairs it with ``complete``); the schema says it applies only to
    ``queued`` and ``executing``. The readings differ on an ``Interlock``,
    a meta-command's own or inherited, with such a percentage.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open progress-stage:reject``); the reading
    above is ``progress-stage:as-given``, which
    ``progress-stage:tcsxtce-0`` and ``all:tcsxtce-0`` give too.
