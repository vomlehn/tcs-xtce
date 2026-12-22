12. .. _reading-ambiguous-12:

    **Which names share a namespace** (`ambiguous 12`_). tcs-xtce follows
    the Element Description (3.3.2): the containers of a ``ContainerSet``,
    of a ``CommandContainerSet`` and of every ``MetaCommand`` in a
    SpaceSystem share one namespace, so two of one name are an issue, and
    a container reference names the nearest container of the name,
    whichever kind it is. A telemetry container can't hold a command's
    container, and a ``CommandContainerSet`` container extends a
    meta-command's only as ``--resolve-open command-container-extend``
    says (`contradictory 23`_); both are refused as unsupported by
    default.

    Why no option: the specification and the schemas leave open which
    container names share a namespace, and the Element Description settles
    it (3.3.2, p. 3-2), as `Where the Element Description settles a
    point`_ says.
