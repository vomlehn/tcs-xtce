* - ``alarm-kinds``
  - ``reject``
  - An alarm with ranges of more than one kind, of
    ``StaticAlarmRanges``, ``ChangeAlarmRanges``,
    ``ChangePerSecondAlarmRanges`` and ``AlarmMultiRanges``, or with
    ranges, labels or patterns and also ``AlarmConditions`` or a
    ``CustomAlarm``, is refused as unsupported (`undefined 41`_).
* -
  - ``most-severe``
  - The alarm's level is the most severe that any of its kinds gives.
    It was the default before 1.0; ``tcsxtce-0`` takes it. Source:
    tcs-xtce's own, as XTCE gives that rule within
    ``AlarmConditions`` and within ``AlarmMultiRanges``.
