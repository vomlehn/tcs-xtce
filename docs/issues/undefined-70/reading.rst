70. .. _reading-undefined-70:

    **A SpaceSystem's alias as a step of a reference path**
    (`undefined 70`_). A step names a SpaceSystem by its name only: a
    step that names no SpaceSystem but is the alias of one at that place
    names nothing, so the reference is unresolved, refused as
    `References that name nothing`_ says, with a message that names the
    SpaceSystem and the name to write.
    Otherwise a SpaceSystem's ``AliasSet`` is ignored. A step written
    with its alias's ``nameSpace`` and ``:`` is refused earlier, by the
    check against the schema (`reading-contradictory-70`_).

    Why no option: the Element Description settles it. It forms a path's
    items "from the @name of SpaceSystem" (660.1-G-2, 3.3.1, p. 3-2) and
    says "Aliases are not visible to NameReferences" (3.4.2.5, p. 3-5),
    as `Where the Element Description settles a point`_ says tcs-xtce
    then follows. Earlier versions had a ``--resolve-open`` option,
    ``system-alias-path``, which refused such a reference as unsupported
    by default; its reading ``not-visible`` is what tcs-xtce now always
    does.
