* - ``empty-context-alarm``
  - ``reject``
  - An XTCE 1.2 ``ContextAlarm`` that defines no alarm is refused as
    unsupported where its type's ``DefaultAlarm`` defines one, as XTCE 1.2
    doesn't say what it gives when its context matches (`contradictory
    82`_).
* -
  - ``no-alarm``
  - Where its context matches, the value is in no alarm, as XTCE 1.3 says,
    and later contexts aren't consulted.
* -
  - ``default-alarm``
  - Where its context matches, it gives what the ``DefaultAlarm`` gives: the
    conversion copies the ``DefaultAlarm``'s conditions into it, and later
    contexts aren't consulted.
