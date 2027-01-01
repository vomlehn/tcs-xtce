* - ``command-alarm-check``
  - ``reject``
  - A value whose type is a parameter type a ``CommandMetaData`` defines
    with an alarm is refused where something other than decoding gives
    it its value: a ``ParameterToSet`` that sets it, or a container or
    meta-command of the ``CommandMetaData`` that packs it. XTCE doesn't
    say whether the alarm of a value set is checked
    (`undefined 153`_).
* -
  - ``on-set``
  - The alarm is checked each time the value is set, as a decoded
    value's is when it arrives: a ``ParameterToSet`` says so
    (``check_alarm``), and ``Mission::set_alarms`` gives the levels of
    the values set in a store. Source: the Element Description, which
    makes a command parameter type's alarm elements those of telemetry
    (4.4.2.3, p. 4-160).
* -
  - ``decode-only``
  - The alarm is checked only on a value decoded; ``set_alarms`` is
    refused. A ``CustomAlarm`` on a value set is refused, as the schema
    says it triggers on changes to the parameter. It was the default
    before 1.0; ``tcsxtce-0`` takes it.
    Source: tcs-xtce's own, as an alarm is a check on what is received.
