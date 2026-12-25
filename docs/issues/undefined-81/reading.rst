81. .. _reading-undefined-81:

    **Checks and transforms in a command's base containers**
    (`undefined 81`_). tcs-xtce rejects an ``ErrorDetectCorrect`` check
    in a base container of a container that a command includes, repeats
    or extends, in the container a meta-command's ``CommandContainer``
    extends (its ``BaseMetaCommand``'s, a base of that, or another
    meta-command's), and in a ``BaseMetaCommand``'s container that an
    included meta-command's extends; and transform algorithms in a base
    container of a container that a command includes or repeats
    (``--resolve-open command-base-check-transform:reject``, its only
    resolution). A reading would cost too much: each place would need
    its own scope for the check or transform, the base's entries, the
    derived container's or the command's, kept apart from telemetry's in
    every language and in the run-time codec, for documents that no
    public one resembles. Transform algorithms in the container a
    meta-command's ``CommandContainer`` extends, and in a
    ``BaseMetaCommand``'s container, transform that container's own
    entries, as a base's do in telemetry; where that container is itself
    derived, inheriting entries, ``--resolve-open
    derived-transform-span:own-entries`` reads it so, and the other
    readings refuse it (`reading-undefined-160`_).
