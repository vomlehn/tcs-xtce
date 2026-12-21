33. .. _reading-undefined-33:

    **An enumeration or integer that chooses an indirect entry**
    (`undefined 33`_). tcs-xtce takes an enumeration's label as the name or
    alias, a label that names no parameter being an issue, and matches an
    integer's decimal text against the names, or aliases, that are integer
    texts. A boolean is refused by default (``--resolve-open
    indirect-boolean:reject``), naming the issue;
    ``indirect-boolean:string`` takes its ``oneStringValue`` or
    ``zeroStringValue`` as the name or alias, as an enumeration's label,
    and one that names no parameter is an issue. A float, binary data, a
    time, an array or an aggregate is an issue, as none of them can be a
    parameter's name or alias.
