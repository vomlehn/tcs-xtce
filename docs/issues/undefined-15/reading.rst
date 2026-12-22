15. .. _reading-undefined-15:

    **Time types: calibrators, epochs and** ``OffsetFrom``
    (`undefined 15`_). tcs-xtce: the calibrator, then ``scale`` and
    ``offset``; the reference time is recorded in the generated
    documentation and never applied, so a time is the seconds from its
    reference. The epochs are ``TAI``, 1958-01-01T00:00:00 TAI, counting
    seconds of TAI; ``GPS``, 1980-01-06T00:00:00 UTC, counting seconds of
    GPS time; and ``J2000``, 2000-01-01T12:00:00 TT, counting seconds of
    TT (see `XTCE extensions`_). An ``xs:dateTime`` value of a time whose
    reference is an ``OffsetFrom`` is rejected (``--resolve-open
    offset-from-value:reject``, its only resolution), as its seconds
    depend on the other time's value at run time. A time held as bytes
    that transform algorithms make into seconds, with units, a ``scale``
    or an ``offset``, is refused by default (``--resolve-open
    time-scale-order:reject``), as nothing says whether they apply to what
    the algorithm gives; ``time-scale-order:after-transform`` takes the
    algorithm's value in the units, then the ``scale`` and ``offset``, as
    a calibrator comes before them, and refuses a ``scale`` of 0, which
    can't be undone to encode. A time held as text, or as bytes with no
    transform, with units, a ``scale`` or an ``offset``, is refused as
    unsupported (``--resolve-open time-text-scale:reject``, its only
    resolution; see `undefined 19`_ too): no reasonable reading exists,
    as nothing says what number the text or bytes are before they are
    scaled.

    The TAI epoch's date is settled: the specification and the XTCE 1.2
    and 1.3 schemas name ``TAI`` without an instant, and the Element
    Description gives it as "International Atomic Time (TAI, January 1,
    1958)" (4.3.2.4.8.6, p. 4-102), which tcs-xtce follows, as `Where the
    Element Description settles a point`_ says. The rest of the point
    stays open.
