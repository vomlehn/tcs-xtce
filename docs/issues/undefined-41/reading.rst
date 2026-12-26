41. .. _reading-undefined-41:

    **How kinds of alarm combine** (`undefined 41`_). tcs-xtce takes the
    most severe level any of them gives, a reading of tcs-xtce's own,
    extending the rule XTCE gives within ``AlarmConditions`` and within
    ``AlarmMultiRanges``. The readings differ on an alarm with ranges of
    more than one kind -- static, change or multi-ranges, such as static
    ranges with change ranges -- where one kind's alone may give the
    level; and on one with ranges -- those, an enumeration's labels or
    ``defaultAlarmLevel``, a string's patterns -- and also
    ``AlarmConditions`` or a ``CustomAlarm``, which may instead replace
    the ranges.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open alarm-kinds:reject``); the reading above
    is ``alarm-kinds:most-severe``, which ``alarm-kinds:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too.
