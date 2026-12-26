81. .. _reading-contradictory-81:

    **How an argument type's** ``ValidRangeSet`` **inherits**
    (`contradictory 81`_). Under ``--resolve-open
    valid-range-inheritance:override``, tcs-xtce 0's reading, an integer
    or float argument type's ``ValidRangeSet`` with ranges replaces its
    base type's, as the Green Book's Table 4-2 (p. 4-19) has a parameter
    type's ``ValidRange`` do, and as its 4.4.4.2 (p. 4-161) has argument
    types inherit as parameter types do. Under
    ``valid-range-inheritance:prepend`` its ranges come before its base
    type's, and a value is valid in any of them, as the same 4.4.4.2 says
    of the ``ValidRangeSet``: "Child items are to be prefixed to any
    parent content". Under ``valid-range-inheritance:intersect`` its
    ranges further bound its base type's, as the XTCE 1.1 schema's
    annotation of an argument type's ``ValidRangeSet`` says, "Used to
    further bound argument values inside the ValidRange for the overall
    Data Type" (XTCE 1.1 schema, lines 903 and 925): a value is valid
    where it lies in one of the type's ranges and in one of its base
    type's, and a type none of whose ranges overlaps any of its base
    type's is refused as invalid, as no value would be valid. The XTCE
    1.3 schema says nothing of it. A ``ValidRangeSet`` with no ranges
    isn't valid XTCE, as the schema requires at least one ``ValidRange``
    in it, and is refused when the document is read. Its
    ``validRangeAppliesToCalibrated`` is as ``--resolve-open
    base-type-merge`` reads it (see `reading-contradictory-9`_): its base
    type's under ``table-rules``, its own under ``replace-or-merge``.
    Under ``prepend`` and ``intersect``, a type whose ranges apply to
    calibrated values where its base type's apply to raw ones, or the
    other way, is refused as unsupported under either reading: the ranges
    they give apply to one kind of value only, so one set's ranges would
    be checked against the other kind of value, and bounding ranges of one
    kind of value by ranges of the other means nothing. Give both the same
    ``validRangeAppliesToCalibrated``, or the resolution ``override``.

    By default tcs-xtce refuses as unsupported an argument type that has
    a ``ValidRangeSet`` where its base type has one with ranges, the case
    the readings differ on (``--resolve-open
    valid-range-inheritance:reject``); the reading of tcs-xtce 0 is
    ``valid-range-inheritance:override``, which
    ``valid-range-inheritance:tcsxtce-0`` and ``all:tcsxtce-0`` give too.
