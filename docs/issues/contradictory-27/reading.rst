27. .. _reading-contradictory-27:

    **Change alarms: absolute or signed** (`contradictory 27`_). tcs-xtce
    compares the absolute value of a ``ChangeAlarmRanges``' change with
    its ranges, as the schema says: "it is further assumed the absolute
    value of each range and sampled value it taken to evaluate the alarm"
    (XTCE 1.3 schema, ``ChangeAlarmRangesType``, line 5920). Ranges with
    bounds of 0 or more, as the annotation sets them with
    ``maxInclusive``, are compared as given, and a range symmetric about
    zero, its minimum the negative of its maximum, both inclusive or both
    exclusive, holds a change exactly when it holds the change's absolute
    value. A range with a negative bound that isn't symmetric about zero
    is refused as unsupported, the only choice, as nothing says what the
    absolute value of such a range is, and no reading of it is reasonable.

    Why no option for a ``ChangeAlarmRanges``: the schema's annotation
    says "To set the ranges use maxInclusive" and compares the change and
    the ranges without their signs (line 5920; XTCE 1.2 the same). The
    Element Description's examples, "severe range: x <= -10 and x >= 10"
    (660.1-G-2, 4.3.2.3.7.4, p. 4-61, and 4.3.2.3.7.5, p. 4-62), use only
    ranges symmetric about zero, where the signed and absolute change
    agree, so they don't contradict it. Earlier versions had
    ``--resolve-open change-sign`` decide it; its reading ``absolute`` is
    what tcs-xtce now always does for a ``ChangeAlarmRanges``, and its
    reading ``signed``, tcs-xtce 0's, no longer applies to one, so
    ``all:tcsxtce-0`` compares its absolute value too.

    A time's ``ChangePerSecondAlarmRanges``, whose type says nothing of
    absolute values (``TimeAlarmRangesType``, lines 6279 and 6281), bounds
    a change in seconds a second, and stays open; the user's decision of
    2026-12-23 ties it to ``--resolve-open change-sign``: by default a
    range of it that isn't symmetric about zero is refused as unsupported
    (``change-sign:reject``); ``change-sign:signed``, which
    ``change-sign:tcsxtce-0`` and ``all:tcsxtce-0`` give too, compares the
    signed change, and ``change-sign:absolute`` its absolute value, as a
    ``ChangeAlarmRanges``' is.
