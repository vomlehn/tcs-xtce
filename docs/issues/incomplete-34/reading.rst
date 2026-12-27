34. .. _reading-incomplete-34:

    **A sample in limits while a context that raised the alarm waits to
    clear it** (`incomplete 34`_). The issue arises only under
    ``--resolve-open context-alarms:fall-through`` (`contradictory 82`_),
    and is read by ``--resolve-open context-held-alarm``. By default,
    ``context-held-alarm:reject``, an alarm is refused as unsupported
    where an enabled ``ContextAlarm`` has a ``minConformance`` above 1
    and another ``ContextAlarm`` or a ``DefaultAlarm`` follows it, as
    only there can the readings give different levels. The refusal is
    reached only once ``alarm-context-count`` is given a reading other
    than ``reject`` (`contradictory 83`_), as that refuses such an alarm
    first. ``context-held-alarm:tcsxtce-0`` and ``all:tcsxtce-0`` give
    ``reject`` too: tcs-xtce 0 had no fall-through.

    Under ``context-held-alarm:sample`` each sample falls through on its
    own level: a context whose criteria hold and that raises nothing for
    the sample passes it on, whether or not it raised the alarm before.
    The ``minConformance`` then counted is that of the definition whose
    level is given, as for every sample under ``fall-through``.

    Under ``context-held-alarm:alarm-state``, as the Green Book's
    4.3.2.3.4 (p. 4-53) has the search stop at a context "in the alarm
    state", a context whose criteria hold, that gave the level now
    reported and raised it, and for which one more sample in limits would
    still leave its ``minConformance`` unmet, judges the sample itself:
    the alarm stays raised, the sample counts towards that
    ``minConformance``, and the definitions after it are not tried. The
    sample that meets the ``minConformance`` clears the context's alarm
    and, the context no longer being in the alarm state, falls through
    to the definitions after it, whose level is reported. A sample out
    of the context's limits is judged by the context under both
    readings. A context holds the alarm only while its criteria hold: a
    sample for which they don't goes to the definitions after it, as
    under ``sample``. Unmonitored, a sample's level is its own and the
    two readings agree.

    The monitor's alarm state remembers which definition gave the level
    reported, to tell which context holds the alarm: the Rust runtime's
    ``AlarmState::arm``, set by ``AlarmState::update_from`` and read by
    ``AlarmState::holds``; the C runtime's ``xtce_pk_alarm_state.arm``,
    ``xtce_pk_alarm_update_from`` and ``xtce_pk_alarm_holds``; and the
    Python ``AlarmState``'s ``update_from`` and ``holds``. The generated
    Rust, C and Python call them under ``alarm-state``, as does the
    run-time codec.
