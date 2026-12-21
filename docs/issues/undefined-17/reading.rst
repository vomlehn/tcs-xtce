17. .. _reading-undefined-17:

    **What a time written in a document means** (`undefined 17`_).
    tcs-xtce reads an ``xs:duration`` as its seconds, and an
    ``xs:dateTime`` as the seconds from its type's ``Epoch``: for
    ``UNIX`` or an epoch given as a date, in the calendar, without leap
    seconds, one without a time zone being UTC; for ``TAI``, ``GPS`` or
    ``J2000``, as a time of UTC with the leap seconds between, and only
    with a time zone (see `XTCE extensions`_): one without is refused as
    unsupported (``--resolve-open time-zone:reject``), as the leap seconds
    counted depend on the zone, which only the document's writer knows.
    ``time-zone:utc`` reads one without a zone as UTC, as one is read for
    the other epochs; it is tcs-xtce's own reading, as no document says
    what a time without a zone is (the Element Description, 3.4.3.2.6,
    p. 3-9, only recommends one). It refuses an
    ``xs:dateTime`` for a time with no ``Epoch`` or an ``OffsetFrom``,
    and a plain number, which is neither form (see Criteria under
    `Supported XTCE`_).
