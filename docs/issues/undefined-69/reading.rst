69. .. _reading-undefined-69:

    **What a ParameterSet's ParameterRef includes** (`undefined 69`_).
    By default, ``--resolve-open parameter-set-ref:reject``, tcs-xtce
    refuses as unsupported a reference, in telemetry or in commanding,
    that would find a parameter only by way of a ``ParameterSet``'s
    ``ParameterRef``, and a ``ParameterRef`` that would give a
    SpaceSystem a name a parameter declared there, or another
    ``ParameterRef``, has already, as only there do the readings differ;
    a ``ParameterRef`` that no name finds a parameter through is taken.
    ``--resolve-open parameter-set-ref:also-here`` gives the parameter it
    names a second name, its own, in the SpaceSystem that holds the
    ``ParameterRef``: a reference there, or from a SpaceSystem within it,
    finds the parameter as it would one declared there, by the same rules
    (see `reading-contradictory-29`_). It is the same parameter, compiled
    once, where it is defined, not a copy. The reference is resolved as
    any parameter reference is; the name must be free there, so a
    parameter declared there or another ``ParameterRef`` with the same
    name is an issue; a ``ParameterRef`` naming another is followed to
    the parameter at the end of the chain, and a chain that loops is
    refused, naming each link. One that names the parameter through an
    alias's namespace (``--resolve-open alias-refs:namespace``) is not
    implemented, as its name isn't known until it is resolved. The
    Element Description says a SpaceSystem holding a ``MetaCommandRef``
    "acts as if" the meta-command were its own (660.1-G-2, 4.4.5.4.2, p.
    4-180), which this reading carries over to a ``ParameterRef`` by
    analogy only. Under ``parameter-set-ref:ignore`` a ``ParameterRef``
    has no effect on names: its reference must name a parameter, and the
    parameter is found only by its own path. tcs-xtce 0 skipped a
    ``ParameterRef``, which ``parameter-set-ref:tcsxtce-0`` and
    ``all:tcsxtce-0`` read as ``ignore``. The run-time codec's lookups by
    name (``Mission::parameter`` and the like) find a parameter by its own
    path only, under every reading.
