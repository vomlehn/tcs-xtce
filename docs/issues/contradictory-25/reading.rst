25. .. _reading-contradictory-25:

    **Inheriting a** ``CommandContainer`` (`contradictory 25`_). tcs-xtce:
    a meta-command without a ``CommandContainer`` has its base's, and a
    ``CommandContainer`` without a ``BaseContainer`` doesn't extend the
    base's container, as the Element Description says: the command's
    packet is its own entries alone, though it keeps its base's
    arguments and assignments.

    Why no option: the Element Description says a meta-command's
    ``CommandContainer`` is "only inherited if the BaseContainer is
    explicitly set" (660.1-G-2, 4.4.5.2.3.4, p. 4-164), and "Otherwise,
    it is not inherited" (Table 4-20, p. 4-164), and that the
    ``BaseContainer`` must be given for the child command to inherit its
    parent's entries (5.6.2, p. 5-20). The schema makes the
    ``BaseContainer`` optional, with no default (XTCE 1.3 schema,
    ``CommandContainerType``'s ``BaseContainer``, line 1881), and its
    annotation (line 1883) speaks only of one that is there; the XTCE 1.3
    specification says only that arguments are inherited (6.1.3.2.1, p.
    14). One sentence of the Element Description conflicts with the
    schema: that "it is required by the XTCE syntax" to give the
    ``BaseContainer`` (4.4.5.2.4.1, p. 4-165), which would make such a
    document invalid. tcs-xtce follows the schema, whose ``minOccurs="0"``
    allows it: the XTCE 1.3 specification makes the schema its normative
    part (clause 2, p. 1, and 6.3, p. 16), and 660.1-G-2 is an
    Informational Report. Earlier versions had a ``--resolve-open`` option
    for the point, ``command-container-base``, which refused such a
    document by default; its reading ``no-extend``, tcs-xtce 0's, is what
    tcs-xtce now always does.

    ``--match-implementation command-container-base:yamcs`` makes such a
    ``CommandContainer`` extend its base's container, as Yamcs does: its
    ``MetaCommandContainerProcessor.encode`` encodes a meta-command's
    ``BaseMetaCommand`` first whenever it has one, whatever its
    ``CommandContainer``'s ``BaseContainer`` says, and reads that
    ``BaseContainer`` only for a meta-command with no ``BaseMetaCommand``
    (checked at Yamcs 5.14.2, lines 38 to 54).
