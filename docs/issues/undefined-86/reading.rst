86. .. _reading-undefined-86:

    **A SpaceSystem named by its own name** (`undefined 86`_). A
    SpaceSystem other than the root is found by its name alone from
    inside itself or below it under every reading, as an item of the
    SpaceSystem above it. Under ``--resolve-open self-name:includes-self``
    each SpaceSystem the search looks in counts itself as a node of the
    tree searched, after its own items, as the Green Book's 3.3.1 a) (p.
    3-2) may be read: the root ``T`` is then found as ``T`` from inside
    it or below it, and under ``name-scope:local`` the SpaceSystem a
    reference is in is found by its own name. ``name-scope:reject`` still
    refuses a SpaceSystem so found that encloses the reference.

    By default tcs-xtce refuses as unsupported an unqualified SpaceSystem
    reference that only the name of a SpaceSystem the search looks in
    matches (``--resolve-open self-name:reject``): name it by its path,
    such as ``/T``. tcs-xtce 0 left such a reference unresolved, an issue
    in the document, which ``self-name:tcsxtce-0`` and ``all:tcsxtce-0``
    give too; that isn't a reading of its own, as it differs from
    ``reject`` only in the kind of refusal.

    The same holds for a relative path's first step. A path is taken
    from the SpaceSystem it is written in, and under ``--resolve-open
    path-scope:upward`` from each one enclosing it too, up to the top of
    the tree; a step names an item of the SpaceSystem it is taken from.
    Under ``includes-self`` the SpaceSystem the path is written in counts
    itself, after its own items, so inside the root ``T`` the path
    ``T/P`` names ``/T/P``, and inside ``/T/S`` the path ``S/P`` names
    ``/T/S/P``, under every ``path-scope`` reading. A SpaceSystem
    enclosing it needs no such counting: from the one above it, the same
    path names the same item, which is why ``path-scope:upward`` finds
    those paths under either reading of this point, and why, from inside
    ``/T/S``, ``T/P`` names nothing under ``path-scope:exact``, which
    takes the path from ``/T/S`` alone. Under ``reject`` such a path is
    refused as unsupported where the readings differ, under
    ``path-scope:exact`` or ``reject``, naming the absolute path to write
    instead; under ``path-scope:upward`` it is taken.
    ``self-name:tcsxtce-0`` and ``all:tcsxtce-0`` leave the first step
    unread so, as tcs-xtce 0
    did: unresolved under ``path-scope:exact``, refused as
    ``path-scope:reject`` says, and found from the top of the tree under
    ``path-scope:upward``.
