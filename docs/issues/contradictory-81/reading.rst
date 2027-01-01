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
    parent content". A ``ValidRangeSet`` with no ranges
    isn't valid XTCE, as the schema requires at least one ``ValidRange``
    in it, and is refused when the document is read. Its
    ``validRangeAppliesToCalibrated`` is as ``--resolve-open
    base-type-merge`` reads it (see `reading-contradictory-9`_): its base
    type's under ``table-rules``, its own under ``replace-or-merge``.
    Under ``prepend``, a type whose ranges apply to calibrated values
    where its base type's apply to raw ones, or the other way, is refused
    as unsupported under either reading: the set it gives applies to one
    kind of value only, so one set's ranges would be checked against the
    other kind of value. Give both the same
    ``validRangeAppliesToCalibrated``, or the resolution ``override``.

    Bounding the type's ranges by its base type's is no reading. The
    XTCE 1.1 schema's annotation of an argument type's ``ValidRangeSet``
    had it, but it spoke of the argument type's own ``ValidRange``, which
    1.2 and 1.3 argument types don't have (XTCE 1.3 schema,
    ``ArgumentIntegerDataType``, line 3592), and 1.2 and 1.3 give an
    argument's ranges as the ones that "define the universe of valid
    values" for it (XTCE 1.3 schema, line 3804; XTCE 1.2 schema, lines
    3626 and 3643), with a base type's attributes ones that "may be
    redefined" (XTCE 1.3 schema, line 3285; XTCE 1.2 schema, line 3088).
    Earlier versions offered it as the reading ``intersect``, which is
    gone, and giving it is an error.

    By default tcs-xtce refuses as unsupported an argument type that has
    a ``ValidRangeSet`` where its base type has one with ranges, the case
    the readings differ on (``--resolve-open
    valid-range-inheritance:reject``); the reading of tcs-xtce 0 is
    ``valid-range-inheritance:override``, which
    ``valid-range-inheritance:tcsxtce-0`` and ``all:tcsxtce-0`` give too.
