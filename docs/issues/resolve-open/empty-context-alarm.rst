* - ``empty-context-alarm``
  - ``reject``
  - An XTCE 1.2 ``ContextAlarm`` that defines no alarm is refused as
    unsupported where its type's ``DefaultAlarm`` defines one, as XTCE 1.2
    doesn't say what it gives when its context matches (`contradictory
    82`_).
* -
  - ``no-alarm``
  - The context gives what an XTCE 1.3 ``ContextAlarm`` that defines no
    alarm gives (the user, 2026-12-31, Q-eca-1): where its context
    matches, it raises no level. Under ``context-alarms:first-active``
    the value is then in no alarm, and neither later contexts nor the
    ``DefaultAlarm`` are consulted; under ``context-alarms:most-severe``
    the ``DefaultAlarm`` isn't consulted, and the level is the most
    severe any other matching context gives, normal where none raises
    one; under ``context-alarms:fall-through`` the later matching
    contexts and then the ``DefaultAlarm`` are tried, and the first to
    raise a level gives it.
* -
  - ``default-alarm``
  - Where its context matches, it gives what the ``DefaultAlarm`` gives: the
    conversion copies the ``DefaultAlarm``'s conditions into it, and the
    context is then evaluated as any other under the
    ``context-alarms`` reading.
