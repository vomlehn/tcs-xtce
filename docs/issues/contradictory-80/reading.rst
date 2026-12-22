80. .. _reading-contradictory-80:

    ``CommandContainer`` **extending another than its**
    ``BaseMetaCommand``'s (`contradictory 80`_). A ``CommandContainer`` of
    a meta-command with a ``BaseMetaCommand`` whose ``BaseContainer``
    names a container other than its ``BaseMetaCommand``'s (or, through
    bases with no ``CommandContainer`` of their own, theirs) is rejected
    by default (``--resolve-open command-base-other:reject``), as the
    schema's annotation and the Green Book (4.4.5.2.4.1, p. 4-165) say
    it names the ``BaseMetaCommand``'s, while the schema's type and the
    same paragraph allow any container. ``command-base-other:named``
    follows the schema's type: it takes the container named as its only
    base, a reading of tcs-xtce's own where nothing says more: the packet
    is that container's entries, then its own, and the
    ``BaseMetaCommand``'s container isn't included, though its arguments
    and argument assignments are still inherited. Another meta-command's
    container named so is then read as `undefined 73`_ says, under
    ``foreign-command-container``. A command that includes such a
    meta-command's container reads it the same way.
