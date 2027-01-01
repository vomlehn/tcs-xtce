72. .. _reading-undefined-72:

    **A size or count from a value with an** ``IncludeCondition``
    (`undefined 72`_). tcs-xtce refuses it by default (``--resolve-open
    size-absent:reject``). ``size-absent:runtime-error`` makes decoding and
    encoding fail with ``Missing``, naming the value, when the value is
    absent; when it is there, it gives the size as any value does. A
    ``DiscreteLookupList`` whose criteria compare such a value is refused
    under both (see `Limitations`_).
    ``size-absent:last-value``, which would take the size from the
    value's last recorded value, read from the current value table, when
    the packet leaves the value out, isn't built yet: the run-time
    codec's sizes don't read the table, and the generated codecs keep
    none. It is the Green Book's reading: instance 0 of a reference is
    "the last decommutated value of the named Parameter (Last Recorded
    Value)" (660.1-G-2, 3.4.4, p. 3-17), and a ``DynamicValue`` looks
    the size up "in the named parameter value table" (3.4.5.3, p. 3-18).
