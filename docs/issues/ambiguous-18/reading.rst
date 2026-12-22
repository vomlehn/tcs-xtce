18. .. _reading-ambiguous-18:

    **How the JSON** ``initialValue`` **of an array of several
    dimensions is laid out** (`ambiguous 18`_). By default, tcs-xtce
    refuses one as unsupported. ``--resolve-open json-dimensions:nested``
    reads it as Yamcs does: arrays inside arrays, the first dimension
    outermost, each with as many values as its dimension has.
