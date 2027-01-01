70. .. _reading-contradictory-70:

    **Aliases in references** (`contradictory 70`_). No reference names
    an item through an alias: a reference with ``:`` is refused by the
    check of every document against the XTCE 1.3 schema, which comes
    before reading it (see `Checking documents against OMG's schema`_),
    with a message saying that names have no ``:`` and that a reference
    names an item by its name.

    Why no option: the schema settles it. Every reference type's pattern
    leaves out ``:`` (XTCE 1.3 schema, ``NameReferenceWithPathType``, line
    5363, and ``ExpandedNameReferenceWithPathType``, line 5371; XTCE 1.2
    schema, ``NameReferenceType``, line 5016), so such a reference is not
    valid XTCE, and the ``AliasType`` annotation says an alias is not to
    be used in a name reference (XTCE 1.3 schema, line 4475). The XTCE
    1.3 specification's reserving ``:`` for implementations to separate
    names from aliases (6.1, p. 5) speaks of implementations, not of
    what a document may hold. Earlier versions had a ``--resolve-open``
    option, ``alias-refs``, whose default refused such a reference too;
    its reading ``namespace``, which read it as ``namespace:alias``
    against the schema, is gone.
