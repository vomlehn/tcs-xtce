61. .. _reading-undefined-61:

    **What a MetaCommandRef imports** (`undefined 61`_). The Element
    Description says the SpaceSystem holding a ``MetaCommandRef`` "acts as
    if the MetaCommand being referenced is in the MetaCommandSet"
    (660.1-G-2, 4.4.5.4.2, p. 4-180), which may mean a second name for
    the meta-command or a copy of it there. The two differ only where a
    reference the meta-command makes by path, such as an
    ``argumentTypeRef``, a ``parameterRef`` or a ``containerRef``, would
    name something else, or nothing, from the referring SpaceSystem than
    from its own, as a name found by looking upward from each would.
    Under ``--resolve-open meta-command-ref:alias``, tcs-xtce 0's reading
    and a reading of tcs-xtce's own, a ``MetaCommandRef`` gives the
    meta-command it names a second name, its own, in the SpaceSystem that
    holds it; the meta-command is compiled once, where it is defined, and
    its references are read from there. By default tcs-xtce refuses a
    ``MetaCommandRef`` whose meta-command makes such a reference as
    unsupported (``--resolve-open meta-command-ref:reject``), naming the
    reference and what it names from each; ``meta-command-ref:tcsxtce-0``
    and ``all:tcsxtce-0`` give ``alias``. A copy compiled again in the
    referring SpaceSystem isn't offered.

    Under every reading, the name must be free in the referring
    SpaceSystem, as a meta-command's own would; a ``MetaCommandRef``
    naming another is followed to the meta-command at the end of the
    chain, each link judged at its own SpaceSystem, and a chain that
    loops is refused, naming each link. One naming a ``BlockMetaCommand``
    is not implemented (see `Not implemented`_).
