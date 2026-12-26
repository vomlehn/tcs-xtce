26. .. _reading-ambiguous-26:

    **Whether the middle of an outside** ``AlarmMultiRanges`` **range is
    normal** (`ambiguous 26`_). A ``Range`` of the outside form puts in
    alarm the values beyond its minimum and maximum; the values between
    them are its middle. By default tcs-xtce refuses as unsupported an
    ``AlarmMultiRanges`` with such a range whose middle holds a value the
    type can have -- for an integer, one its encoding holds -- that no
    other range covers (``--resolve-open multi-range-inside:reject``). A
    range at ``normal`` over the middle settles it, and is the change to
    make to the document.

    ``multi-range-inside:normal-inside`` takes the middle as normal, as the
    schema's note on ``rangeForm`` draws the outside form; another range
    over part of it still raises that part to its own level.
    ``multi-range-inside:unspecified-inside`` takes the middle as in no
    range, which the schema calls non-normal, at the level
    ``--resolve-open multi-range-outside`` chooses (`undefined 43`_), as
    tcs-xtce 0 read it; ``multi-range-inside:tcsxtce-0`` and
    ``all:tcsxtce-0`` give it too. Under it, ``multi-range-outside:reject``
    refuses the document instead.
