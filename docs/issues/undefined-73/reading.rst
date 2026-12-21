73. .. _reading-undefined-73:

    **Another meta-command's** ``CommandContainer`` **extended**
    (`undefined 73`_). A
    ``CommandContainer`` of a meta-command without a ``BaseMetaCommand``
    whose ``BaseContainer`` names another meta-command's
    ``CommandContainer`` is rejected by default (``--resolve-open
    foreign-command-container:reject``). ``foreign-command-container:own-arguments``
    takes the extended container's ``ArgumentRefEntry``
    elements as the extending meta-command's arguments of the same names,
    as a ``CommandContainerSet`` container's are, refusing one it hasn't;
    what that container extends in turn is taken the same way, and its
    ``RestrictionCriteria`` fix or check values as a command's own do.
    The other meta-command must have no ``BaseMetaCommand`` itself, as
    the reading doesn't say where its argument assignments would go.
    A command that includes such a meta-command's container reads it the
    same way.
