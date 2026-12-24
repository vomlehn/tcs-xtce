91. .. _reading-undefined-91:

    **A relative path not found from its own SpaceSystem**
    (`undefined 91`_). By default, ``--resolve-open path-scope:reject``,
    tcs-xtce refuses as unsupported a relative path that doesn't start
    with ``.`` or ``..``, such as ``Bus/Voltage``, where it names nothing
    from the SpaceSystem the reference is in but names something from
    one that encloses it, or from the top of the tree, above every
    document's root, as only there do the readings differ. A path that
    names something from its own SpaceSystem is taken, and one that
    names nothing from anywhere is an unresolved reference, an issue in
    the document, under every reading. Under ``path-scope:exact`` it
    names only what it points to from its own SpaceSystem, as the Element
    Description says ("a qualified NameReference refers to an item
    specifically pointed to by the path", 660.1-G-2, 3.3.1, p. 3-2); tcs-xtce 0
    read it so, which ``path-scope:tcsxtce-0`` and ``all:tcsxtce-0`` give too.
    Under ``path-scope:upward`` it is looked for from the SpaceSystem the
    reference is in, then from each that encloses it in turn, nearest first, and
    last from the top of the tree, as Yamcs does (its ``ReferenceFinder``), the
    first that names something winning. The run-time codec's lookups by path
    (``Mission::parameter`` and the like) follow the reading the mission was
    read with, and under ``reject`` refuse such a path with a ``LookupError``
    that says why.
