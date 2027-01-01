32. .. _reading-contradictory-32:

    **What a name may hold** (`contradictory 32`_). tcs-xtce follows the
    XTCE 1.2 and 1.3 schemas' ``NameType``, always: a name with ``.``,
    ``[``, ``]``, ``:``, ``/``, a space, a tab or a line break, or an
    empty one, is an issue, and a name may hold any other character.

    Why no option: the specification says that its schema is normative,
    and that "A compliant database is an XML file that complies with this
    schema" (XTCE 1.3, clause 2, p. 1; the Overview, p. viii, and 6.3,
    p. 16, say the same, 6.3 adding the rules of the schema's ``appinfo``
    annotations). ``NameType``'s pattern is the schema's rule for
    names, and no ``appinfo`` narrows it. The "Note on Names" of the
    specification's text (6.1, p. 5, in 1.2 and 1.3 alike), which allows
    fewer characters, is no validity rule, so a name it leaves out but
    the pattern allows is still compliant, and clause 2 asks a fully
    compliant implementation to read "any databases compliant with this
    specification". The Note also can't be read literally: it allows
    "a-z letters" and then says names are case sensitive. Earlier
    versions had a ``--resolve-open`` option for the point,
    ``name-characters``, which refused such a name by default; its
    reading ``permissive``, tcs-xtce 0's, is what tcs-xtce now always
    does.
