15. .. _reading-contradictory-15:

    ``RepeatEntry`` ``Count`` (`contradictory 15`_). tcs-xtce: the count
    is the number of entries, as XTCE 1.3 says and Yamcs does; a fixed
    count below 1 is refused, and one another value gives may be 0, for
    no entries. ``--resolve-open repeat-count:count-extra`` reads it as the
    Element Description does, a count from a ``DiscreteLookupList`` too.
    A repeated container with no entries takes only the bits of its
    copies' ``Offset``.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open repeat-count:reject``); the reading above is
    ``repeat-count:count-all``, which ``repeat-count:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too.
