19. .. _reading-ambiguous-19:

    **Whether a block and a meta-command may share a name**
    (`ambiguous 19`_). tcs-xtce lets a ``BlockMetaCommand`` have the name
    of a meta-command in its SpaceSystem, its own or one a
    ``MetaCommandRef`` gives: their names are kept apart, and a step or
    reference with the name means the meta-command.

    Why no option: whether a document is valid is decided by the schema
    and the rules its appinfo annotations state (XTCE 1.3, 6.3, p. 16),
    and the schema gives the two their own keys, ``metaCommandNameKey``
    and ``blockMetaCommandNameKey`` (XTCE 1.3 schema, lines 53 and 99;
    XTCE 1.2 schema, the same lines), so a shared name is valid. The one
    text that may say otherwise, ``MetaCommandSetType``'s "Duplicates are
    invalid based on the name attribute of MetaCommand and
    BlockMetaCommand" (line 1992), is a documentation annotation, which
    gives meaning but can't make a document invalid. Earlier versions
    refused such a name by default, with the ``--resolve-open`` issue
    ``block-names`` and its reading ``separate`` to allow it; the issue
    is gone.
