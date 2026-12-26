* - ``unlisted-enum-alarm``
  - ``reject``
  - Under ``unlisted-enum:accept``, an alarm on an enumerated type whose
    integer encoding can hold a raw value that no label lists is
    rejected.
* -
  - ``default-level``
  - Such a value is at the alarm's ``defaultAlarmLevel`` (`undefined
    46`_). It was the default before 1.0; ``tcsxtce-0`` takes it.
    Source: tcs-xtce's own, as the schema's ``defaultAlarmLevel`` is
    for values no alarm matches.
* -
  - ``watch``, ``warning``, ``distress``, ``critical``, ``severe``
  - It is at that level; labels no ``EnumerationAlarm`` names keep the
    ``defaultAlarmLevel``. Normal isn't offered, as the schema makes
    such a value an alarm case. Source: the schema's
    ``EnumerationAlarmType``.
