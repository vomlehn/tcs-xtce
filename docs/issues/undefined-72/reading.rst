72. .. _reading-undefined-72:

    **A size or count from a value with an** ``IncludeCondition``
    (`undefined 72`_). tcs-xtce refuses it by default (``--resolve-open
    size-absent:reject``). ``size-absent:runtime-error`` makes decoding and
    encoding fail with ``Missing``, naming the value, when the value is
    absent; when it is there, it gives the size as any value does. A
    ``DiscreteLookupList`` whose criteria compare such a value is refused
    under both (see `Limitations`_).
