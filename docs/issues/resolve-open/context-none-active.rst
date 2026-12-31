* - ``context-none-active``
  - ``reject``
  - An alarm with context alarms and no ``DefaultAlarm`` is refused as
    unsupported, unless its contexts always match: one compares a value
    that is never absent with a constant by ``==``, another with the same
    constant by ``!=`` (`incomplete 42`_).
* -
  - ``normal``
  - Where no context's criteria hold, the value has the level normal,
    and a monitored sample counts as one in limits. It was the default
    before 1.0; ``tcsxtce-0`` takes it. Source: tcs-xtce's own.
* -
  - ``no-level``
  - Where no context's criteria hold, the value has no level, and a
    monitored sample is recorded but not counted. Source: Yamcs 5.14.2's
    ``ParameterAlarmChecker``, which gives no monitoring result.
