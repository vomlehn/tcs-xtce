86. .. _reading-undefined-86:

    **A SpaceSystem named by its own name** (`undefined 86`_). A
    SpaceSystem is found by its name only as an item of the SpaceSystem
    above it, never from inside itself. So a SpaceSystem other than the
    root is found by its name alone from inside itself or below it, as an
    item of the one above it, while the root ``T`` named ``T`` from inside
    it is an unresolved reference, refused as `References that name
    nothing`_ says: name it by its path, ``/T``. The same holds for a relative path's first step: a
    step names an item of the SpaceSystem the path is taken from, so
    inside the root ``T`` the path ``T/P`` names nothing under
    ``--resolve-open path-scope:exact``, nor does ``S/P`` inside
    ``/T/S``; under ``path-scope:upward``, which takes the path from each
    SpaceSystem enclosing it too, the one above finds it.

    Why no option: the schema and the Element Description settle it. An
    unqualified reference "refers to an item in the SpaceSystem the
    reference is used in" (XTCE 1.3 schema, ``NameReferenceWithPathType``,
    line 5360; XTCE 1.2 schema, line 5013), and no SpaceSystem is an item
    of itself; the Element Description's search goes on to the
    SpaceSystems above it (660.1-G-2, 3.3.1 a), p. 3-2), looking at their
    items in turn, and the root is an item of none. Earlier versions had
    a ``--resolve-open`` option, ``self-name``, which refused such a
    reference as unsupported by default; the unresolved reference its
    pin ``self-name:tcsxtce-0`` gave, tcs-xtce 0's, is what tcs-xtce now
    always does, and its reading ``includes-self`` is gone.
