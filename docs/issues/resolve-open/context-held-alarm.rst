* - ``context-held-alarm``
  - ``reject``
  - Under ``context-alarms:fall-through``, an alarm with an enabled
    ``ContextAlarm`` whose ``minConformance`` is above 1, followed by
    another ``ContextAlarm`` or a ``DefaultAlarm``, is refused as
    unsupported, as XTCE doesn't say whether a sample in that context's
    limits, while the alarm it raised waits to clear, falls through
    (`incomplete 34`_).
* -
  - ``sample``
  - Each sample falls through on its own level: a context that raises
    nothing for it passes it on, whether or not it raised the alarm.
    Source: the fall-through of `contradictory 82`_, applied to each
    sample.
* -
  - ``alarm-state``
  - A context whose criteria hold and that holds the alarm raised,
    waiting for its ``minConformance`` samples in limits, judges the
    sample itself, until that ``minConformance`` is met. Source: 660.1-G-2,
    4.3.2.3.4, p. 4-53, "active or in the alarm state".
