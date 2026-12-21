70. .. _reading-undefined-70:

    **A SpaceSystem's alias as a step of a reference path**
    (`undefined 70`_). By default tcs-xtce rejects as unsupported a
    reference whose path has a step that names no SpaceSystem but is the
    alias of one at that place, written alone or after its
    ``nameSpace`` and ``:``, naming the SpaceSystem; name it by its name
    instead (``--resolve-open system-alias-path:reject``, as tcs-xtce 0
    did, which ``system-alias-path:tcsxtce-0`` and ``all:tcsxtce-0`` give
    too). Under ``system-alias-path:not-visible`` such a step names
    nothing, as the Green Book's note at 3.4.2.5 (p. 3-5) says, "Aliases
    are not visible to NameReferences", so the reference is unresolved, an
    issue in the document, which ``--skip-unsupported`` doesn't skip.
    Otherwise a SpaceSystem's ``AliasSet`` is ignored: a step that is no
    SpaceSystem's name or alias names nothing, as before.
