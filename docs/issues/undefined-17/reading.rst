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
    p. 3-9, only recommends one). ``time-zone:epoch-scale`` reads one
    without a zone as a time of the epoch's own time scale instead, in
    its calendar, which has no leap seconds: International Atomic Time
    for ``TAI`` (1958-01-01T00:00:00 TAI), GPS time for ``GPS``
    (1980-01-06T00:00:00 GPS time, 19 seconds behind TAI), and
    Terrestrial Time for ``J2000`` (2000-01-01T12:00:00 TT, 32.184
    seconds ahead of TAI). So ``1958-01-02T00:00:00`` is 86400 seconds
    from the ``TAI`` epoch, and a time before 1972 or after the leap
    second table's end is read too, where UTC has no count of leap
    seconds to give. It is as reasonable as ``utc``: the scales are the
    ones the epochs are defined in, and the Element Description names the
    ``TAI`` epoch after International Atomic Time (4.3.2.4.8.6, p.
    4-102). The relations of TT and TAI are those of G. Petit and B.
    Luzum (eds.), "IERS Conventions (2010)", IERS Technical Note No. 36,
    2010; GPS time's epoch is that of the Navstar GPS interface
    specification, IS-GPS-200 (no link checked for either). It refuses an
    ``xs:dateTime`` for a time with no ``Epoch`` or an ``OffsetFrom``,
    and a plain number, which is neither form (see Criteria under
    `Supported XTCE`_).
