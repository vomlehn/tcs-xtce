29. .. _reading-contradictory-29:

    **Where an unqualified name is looked for** (`contradictory 29`_).
    tcs-xtce searches upward for an unqualified name, as the Element
    Description says (``--resolve-open name-scope:local`` looks in its
    SpaceSystem alone, as the schema says). An unqualified
    ``namespace:alias`` reference, read so under ``--resolve-open
    alias-refs:namespace``, is a name too, and is looked for in the same
    places. The run-time codec's lookups of an unqualified name
    (``Mission::parameter`` and the like) follow the reading the mission
    was read with, and under ``reject`` refuse one found only in an
    enclosing SpaceSystem with a ``LookupError`` that says why. Where a
    relative path is looked for is `reading-undefined-91`_.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open name-scope:reject``); the reading above is
    ``name-scope:upward``, which ``name-scope:tcsxtce-0`` and ``all:tcsxtce-0``
    give too.
