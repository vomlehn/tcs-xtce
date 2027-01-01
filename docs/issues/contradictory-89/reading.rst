89. .. _reading-contradictory-89:

    **A one-character name before an index or a member**
    (`contradictory 89`_). tcs-xtce takes a ``parameterRef`` or
    ``outputParameterRef`` with an index or a member after a name of one
    character, such as ``a[1]``, ``q.w``, ``S/a[1]``, ``/S/a.b[2]`` or
    ``a[1][2].b``, and follows it to the array element or aggregate member
    it names, as it does ``ab[1]`` and ``ab.c``, always. It departs from
    the pattern of ``ExpandedNameReferenceWithPathType`` for exactly this
    case: a schema validator that applies the pattern exactly refuses
    such a value, and tcs-xtce excuses that refusal (see `Checking
    documents against OMG's schema`_); every other value the pattern
    refuses is still refused.

    Why no option: the normative texts conflict, and the Green Book
    breaks the tie. Against such a reference stands only the type's
    pattern (XTCE 1.3 schema, line 5371). For it stand the type's
    annotation (line 5368), which says arrays and aggregates are
    possible and that the name is a ``NameType``, which may be one
    character (line 5325); the sibling type
    ``ExpandedNameReferenceNoPathType`` (line 5355), the same reference
    without a path, whose pattern allows ``a[1]``; the XTCE 1.3
    specification's Note on Names (6.1, p. 5), which reserves ``.`` and
    ``[]`` for members and indexes whatever the name's length; and the
    Element Description's grammar of such a reference, a name, then an
    optional member or array index (660.1-G-2, 3.3.3.2, p. 3-3). The
    pattern's refusal reads as a fault in how it is built, not as a rule
    meant: its group for indexes and members begins with a second name, so the
    name before an index or a member must be split in two, and one
    character can't be; the same construction lets a name follow an
    index directly, as in ``ab[1]c`` (`undefined 143`_). In XTCE 1.2
    every such reference is a ``NameReferenceType`` (XTCE 1.2 schema,
    line 5011, its pattern at line 5016), which allows no index or
    member at all. Earlier versions had a ``--resolve-open`` option for
    the point, ``path-short-name``, whose default refused such a
    reference; it is gone.

    A reference that neither the pattern nor the rest of XTCE allows is
    refused as the document is read, saying what a reference is: an
    empty one, an index that isn't a whole number in brackets (``a[]``,
    ``a[x]``, ``a[-1]``), a ``.`` with no member's name after it
    (``a.``, ``a..b``), an index or a member in the path before the last
    ``/``, a path that ends in ``/``, ``.`` or ``..`` with no name, and a
    name directly after an index of a one-character name (``a[1]x``). A
    name directly after an index of a longer name, as in ``ab[1]c``,
    which only the pattern allows, is refused too, as the document is
    read, with no setting to relax it (`undefined 143`_). A reference
    with ``:`` is refused by the schema's pattern (see
    `reading-contradictory-70`_). The check doesn't rest on a schema
    validator's reading of the pattern: libxml2 2.15.2's takes ``a[1]``
    and ``a[1]x`` alike, through a fault in how it matches such
    patterns.
