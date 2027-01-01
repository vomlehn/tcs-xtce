73. .. _reading-undefined-73:

    **Another meta-command's** ``CommandContainer`` **extended**
    (`undefined 73`_). A ``CommandContainer`` whose ``BaseContainer``
    names the ``CommandContainer`` of a meta-command other than its
    ``BaseMetaCommand`` is refused as unsupported, with a message saying
    that container is private to its meta-command; a command that
    includes such a meta-command's container is refused the same way.

    Why no option: the schema makes a meta-command's ``CommandContainer``
    private but for a meta-command that names it through
    ``BaseMetaCommand`` (XTCE 1.3 schema, line 2039), as
    `reading-contradictory-23`_ says, so the case this issue asks about,
    whose arguments such a container holds, doesn't arise in a document
    that keeps that rule. The ``--resolve-open`` issue
    ``foreign-command-container``, whose ``own-arguments`` reading took
    them as the extending meta-command's, is gone.
