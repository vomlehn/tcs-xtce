91. .. _reading-undefined-91:

    **A relative path not found from its own SpaceSystem**
    (`undefined 91`_). By default, ``--resolve-open path-scope:upward``,
    tcs-xtce looks for a relative path that doesn't start with ``.`` or
    ``..``, such as ``Bus/Voltage``, from the SpaceSystem the reference
    is in, then from each that encloses it in turn, nearest first, and
    last from the top of the tree, above every document's root, as Yamcs
    does (its ``ReferenceFinder``), the first that names something
    winning. A path that names something from its own SpaceSystem is
    taken, and one that names nothing from anywhere is an unresolved
    reference under every reading, refused as `References that name
    nothing`_ says.

    This default is the user's decision (2026-12-22), and an exception
    to two rules tcs-xtce otherwise keeps. The Element Description, the
    only document that says anything on the point, reads as ``exact``:
    "a qualified NameReference refers to an item specifically pointed to
    by the path" (660.1-G-2, 3.3.1, p. 3-2); where XTCE is silent and the Element Description
    settles a point, tcs-xtce otherwise follows it. And another
    implementation's behaviour is otherwise never a default. Yamcs's
    reading is taken because documents written for Yamcs rely on it and
    it treats a path as ``name-scope:upward`` treats an unqualified
    name; a note to the XTCE committee asks it to settle the point.

    Under ``path-scope:exact`` the path names only what it points to
    from its own SpaceSystem, as the Element Description says; tcs-xtce
    0 read it so, which ``path-scope:tcsxtce-0`` and ``all:tcsxtce-0``
    give too. Under ``path-scope:reject`` tcs-xtce refuses as
    unsupported a path that names nothing from its own SpaceSystem but
    names something from one that encloses it, or from the top of the
    tree, as only there do the readings differ. The run-time codec's
    lookups by path (``Mission::parameter`` and the like) follow the
    reading the mission was read with, and under ``reject`` refuse such
    a path with a ``LookupError`` that says why.
