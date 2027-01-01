89. .. _reading-contradictory-89:

    **A one-character name before an index or a member**
    (`contradictory 89`_). tcs-xtce refuses as invalid, as it reads the
    document, a ``parameterRef`` or ``outputParameterRef`` with an index or
    a member after a name of one character, such as ``a[1]``, ``a.b``,
    ``S/a[1]`` or ``/S/a.b[2]``, as the schema's pattern does, naming it and
    saying where it is, always. With a name of two or more characters, as
    in ``ab[1]`` and ``ab.c``, the reference is taken.

    Why no option: the pattern of ``ExpandedNameReferenceWithPathType``
    (XTCE 1.3 schema, line 5371), read as XML Schema reads a pattern,
    against the whole value, allows an index or a member only after a
    name of two or more characters, and the specification makes the
    schema its normative part, a compliant document being one that
    complies with it (XTCE 1.3, clause 2, p. 1, and 6.3, p. 16). The
    type's annotation (line 5368), which says the name is a
    ``NameType``, is documentation, which gives meaning but makes no
    document valid; the specification's Note on Names (XTCE 1.3, 6.1, p.
    5), which reserves ``.`` and ``[]`` for such references, and the
    Element Description's grammar of a reference (660.1-G-2, 3.3.3.2, p.
    3-3) point the other way only by implication. In XTCE 1.2 every such
    reference is a ``NameReferenceType`` (XTCE 1.2 schema, line 5011,
    its pattern at line 5016), which allows no index or member at all.
    Earlier versions had a ``--resolve-open`` option for the point,
    ``path-short-name``, whose reading ``any-name``, tcs-xtce 0's, took
    such a reference as the annotation reads it; it is gone, and no other
    implementation's behaviour was checked for a ``--match-implementation``
    reading.

    A reference that neither the pattern nor the
    annotation allows is refused as the document is read, saying what a
    reference is: an empty one, an index that isn't a whole number in
    brackets (``a[]``, ``a[x]``, ``a[-1]``), a ``.`` with no member's name
    after it (``a.``, ``a..b``), an index or a member in the path before
    the last ``/``, a path that ends in ``/``, ``.`` or ``..`` with no
    name, and a name directly after an index of a one-character name
    (``a[1]x``). A name directly after an index of a longer name, as in
    ``ab[1]c``, which only the pattern allows, is refused too, as the
    document is read, under every reading, with no setting to relax it
    (`undefined 143`_). A reference with ``:`` is
    refused by the schema's pattern whatever this point's reading (see
    `reading-contradictory-70`_). The
    check doesn't rest on a schema validator's reading of the pattern:
    libxml2's takes ``a[1]x``.
