36. .. _reading-undefined-36:

    **How a received command is recognised** (`undefined 36`_). Argument
    assignments and ``==`` criteria choose a command among those derived
    from one; one with neither matches any packet its base matches. Where
    more than one may match, ``--resolve-open derived-match`` reads it as
    for containers (`reading-undefined-24`_): ``reject``, the default,
    refuses the later command, ``first``, tcs-xtce 0's reading, takes the
    first in document order, ``runtime-error`` fails with ``Ambiguous``,
    and ``most-derived`` takes the one reached through the most
    derivations. Under ``most-derived`` a concrete meta-command is taken
    only where its own assignments hold too, including those a
    meta-command derived from it replaces.
