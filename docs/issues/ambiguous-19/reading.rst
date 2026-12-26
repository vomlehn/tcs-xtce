19. .. _reading-ambiguous-19:

    **Whether a block and a meta-command may share a name**
    (`ambiguous 19`_). By default a ``BlockMetaCommand`` with the name of
    a meta-command in its SpaceSystem, its own or one a
    ``MetaCommandRef`` gives, is rejected; ``--resolve-open
    block-names:separate`` allows it, and a step or reference with the
    name then means the meta-command.
