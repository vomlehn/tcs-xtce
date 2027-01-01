34. .. _reading-incomplete-34:

    **A sample in limits while a context that raised the alarm waits to
    clear it** (`incomplete 34`_). Not reached: the point arose only
    where an in-effect ``ContextAlarm`` that raised nothing passed a
    sample on to the definitions after it, and the first context whose
    ``ContextMatch`` holds now always judges the sample
    (`reading-contradictory-82`_). Earlier versions had a
    ``--resolve-open`` option, ``context-held-alarm``, with the monitor
    functions it used (``AlarmState::update_from`` and
    ``AlarmState::holds``, ``xtce_pk_alarm_update_from`` and
    ``xtce_pk_alarm_holds``); they are gone with the reading that reached
    it. Whether a run of samples counted towards a ``minConformance``
    carries across a change of context is `contradictory 83`_.
