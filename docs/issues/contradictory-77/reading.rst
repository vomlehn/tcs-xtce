77. .. _reading-contradictory-77:

    **An aggregate member that is an array** (`contradictory 77`_).
    tcs-xtce takes such a member and lays it out as any member is laid
    out: packed, with no alignment or padding (`ambiguous 4`_), its size
    fixed by its array type's ``DimensionList``. Its size may come from a
    parameter or argument decoded before the aggregate, as any member's
    may; from another member of the same aggregate, or of one around it,
    only with ``--match-implementation member-reference:yamcs`` (see
    `Matching other implementations: --match-implementation`_). Yamcs
    lays such a member out the same way.

    Why no option: the schema's type lets a ``Member`` name any type, an
    array type too, and its only ``appinfo`` there forbids circular
    references, so a document with such a member is valid, and the
    specification asks a fully compliant tool to interpret any valid
    document (XTCE 1.3, 2, p. 1). Against it stands only ``MemberType``'s
    annotation, "References to an array data type is currently not
    supported" (XTCE 1.3 schema, line 3672), and the Element Description
    sides with the schema's type, allowing array members in several
    places (660.1-G-2, 4.3.2.4.11.2, p. 4-110; 4.3.3, p. 4-121; 5.9, p.
    5-30). The ``--resolve-open`` issue ``aggregate-array``, with its
    ``reject`` reading, and the ``--match-implementation`` departure
    ``aggregate-array:yamcs``, which now does what tcs-xtce does, are
    gone. tcs-xtce 0 refused such a member.
