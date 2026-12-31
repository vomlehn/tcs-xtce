17. .. _reading-incomplete-17:

    **When an alarm that reads another parameter is evaluated again**
    (`incomplete 17`_). The point takes in a ``ValidityCondition`` as
    well as an alarm, as the user ruled on 2026-12-22: each judges its
    parameter's value with other parameters' values. By default
    tcs-xtce refuses as unsupported an alarm whose ``AlarmConditions``
    or ``ContextMatch``, or a ``ValidityCondition`` whose criteria, read
    a parameter that some packet holds without the value judged, naming
    both (``--resolve-open alarm-reevaluation:reject``); with
    ``--skip-unsupported`` the packet leaves the alarm or condition out.
    The point is never reached for the ``ValidityCondition`` of a
    parameter that no container holds, whose value is one set or its
    ``initialValue``, whatever it reads and under every reading of
    ``validity-without-packet`` (`reading-undefined-192`_): being
    evaluated again concerns a sample of the judged parameter arriving
    in its packet, and such a parameter never comes in one (the user,
    2026-12-27, Q-174-A, kept on 2026-12-31, Q-vwp-3). Nor is it
    reached for an alarm or ``ValidityCondition`` that reads an
    algorithm's output that no container holds: the output comes in no
    packet, so no packet without the value judged updates it, and the
    alarm or condition is judged once for each packet of its own
    parameter, at the point ``derivation-order`` gives
    (`reading-undefined-185`_; the user, 2026-12-31, Q-do-1).
    Where every packet holding the parameter read holds the value
    judged too, every reading gives the same result, and the alarm or
    condition is evaluated as usual. The readings differ where the
    packet that holds the value judged doesn't hold the parameter read,
    which the run-time codec otherwise reads from the current value
    table (`reading-undefined-168`_). Under
    ``alarm-reevaluation:same-packet``, tcs-xtce 0's reading, an alarm or
    condition is evaluated when a packet holding its value is decoded,
    with that packet's values alone: the parameter read has no value
    there, whatever the table holds, and what a comparison of it gives
    is what the ``no-value-yet-`` point of the condition's context gives
    a parameter with no value (`reading-undefined-129`_), with or
    without an ``initialValue``: ``no-value-yet-context`` for an alarm's
    ``ContextMatch`` and ``no-value-yet-validity`` for a
    ``ValidityCondition``, each refusing it under its ``reject``, and
    ``no-value-yet-alarm``, which refuses it, for an ``AlarmConditions``.
    ``alarm-reevaluation:tcsxtce-0`` and ``all:tcsxtce-0`` give
    ``same-packet`` too. Under ``alarm-reevaluation:own-update`` it is
    evaluated when its own parameter is updated, with the latest value
    of each other parameter, as XTCE says of a ``CustomAlarm``: the
    table's value of a parameter the packet doesn't hold. In a packet
    that holds them all that is the packet's values, which gives what
    ``same-packet`` does. ``alarm-reevaluation:any-named``, evaluating
    the alarm or condition again whenever a parameter it reads is
    updated, is refused as not implemented: in a packet without the
    value judged it needs that value from an earlier packet, and a
    processor to evaluate it when the other packet comes.
