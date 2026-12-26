77. .. _reading-contradictory-77:

    **An aggregate member that is an array** (`contradictory 77`_).
    By default tcs-xtce refuses such a member as unsupported, naming the
    issue (``--resolve-open aggregate-array:reject``), as the schema's
    annotation of ``MemberType`` says it is "not supported"; tcs-xtce 0
    refused it too, and ``aggregate-array:tcsxtce-0`` and
    ``all:tcsxtce-0`` give that. ``--resolve-open aggregate-array:allow``
    lays it out as the Element Description allows (660.1-G-2,
    4.3.2.4.11.2, p. 4-110): packed, with no alignment or padding, as any
    member (`ambiguous 4`_). ``--match-implementation
    aggregate-array:yamcs`` does the same, as Yamcs does; as the two
    agree, both may be given, though ``aggregate-array:reject`` given
    with it is refused as giving the issue twice. Its size may come from a parameter or
    argument decoded before the aggregate, as any member's may; from
    another member of the same aggregate, or of one around it, only with
    ``member-reference:yamcs`` too (see `Matching other implementations: --match-implementation`_).
