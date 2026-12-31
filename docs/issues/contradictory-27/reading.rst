27. .. _reading-contradictory-27:

    **Change alarms: absolute or signed** (`contradictory 27`_). tcs-xtce
    compares the signed change with the ranges as given, as the Element
    Description's examples do: "severe range: x <= -10 and x >= 10"
    (660.1-G-2, 4.3.2.3.7.4, p. 4-61, and 4.3.2.3.7.5, p. 4-62).
    ``--resolve-open change-sign:absolute`` compares the change's absolute
    value with them, as the schema says: "it is further assumed the
    absolute value of each range and sampled value it taken to evaluate
    the alarm" (XTCE 1.3 schema, ``ChangeAlarmRangesType``, line 5920).
    The two agree on a range symmetric about zero, its minimum the
    negative of its maximum, both inclusive or both exclusive: such a
    range holds a change exactly when it holds the change's absolute
    value. On any other range they differ, for changes of one sign at
    least. Under ``absolute``, a range with a negative bound that isn't
    symmetric about zero is refused as unsupported, as nothing says what
    the absolute value of such a range is; ranges with bounds of 0 or
    more, as the schema's annotation sets them with ``maxInclusive``, are
    compared as given. A time's ``ChangePerSecondAlarmRanges``, whose
    type says nothing of absolute values, bounds a change in seconds a
    second, and is read the same way under each resolution, as a
    ``ChangeAlarmRanges`` is (the user, 2026-12-23): refused, compared
    signed, or compared as an absolute value.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open change-sign:reject``); the reading above
    is ``change-sign:signed``, which ``change-sign:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too.
