20. .. _reading-undefined-20:

    **Enumeration ranges that overlap** (`undefined 20`_). tcs-xtce
    refuses as invalid an enumeration two of whose labels share a raw
    value, whether each gives it as ``value`` or within its ``value`` to
    ``maxValue`` range.

    Why no option: the schema's appinfo on ``EnumerationList``, which the
    specification makes part of what a valid document must meet (XTCE 1.3,
    6.3, p. 16), says to "Check that values do not overlap in the
    mappings" (XTCE 1.3 schema, lines 3483 and 3506; XTCE 1.2 schema,
    lines 3330 and 3353). A range maps each value in it to its label, so
    ranges that overlap overlap in the mappings, and a document that has
    them is in error. The list is also "Unordered", which leaves no
    label listed first to prefer. Earlier versions had a
    ``--resolve-open`` option for the point, ``enum-overlap``, which
    refused such ranges as unsupported by default; its reading ``first``,
    which gave a value in two ranges the label listed first, is gone, as
    the schema rules it out.
