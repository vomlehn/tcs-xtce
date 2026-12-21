64. .. _reading-contradictory-64:

    **Which way a transmission constraint works** (`contradictory 64`_). No
    reading needed: tcs-xtce reports a transmission constraint's condition
    as data and never acts on it (see Sending a command under `Supported
    XTCE`_), so the application decides whether a true condition allows
    sending or blocks it.

    ``--resolve-open constraint-sense``, which would let tcs-xtce report
    the reading an application should apply, is planned though not yet
    implemented (see `Not implemented`_).
