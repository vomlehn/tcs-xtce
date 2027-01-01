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
    ``alarm-reevaluation:own-update`` it is evaluated when its own
    parameter is updated, with the latest value of each other parameter,
    as XTCE says of a ``CustomAlarm``: the table's value of a parameter
    the packet doesn't hold. In a packet that holds them all that is the
    packet's values. ``alarm-reevaluation:any-named``, evaluating
    the alarm or condition again whenever a parameter it reads is
    updated, is refused as not implemented: in a packet without the
    value judged it needs that value from an earlier packet, and a
    processor to evaluate it when the other packet comes.

    Earlier versions also offered the reading ``same-packet`` of
    ``alarm-reevaluation``, tcs-xtce 0's reading, under which the alarm or
    condition was judged with the values of its own packet alone, the
    parameter read having no value there whatever the table held. It is
    gone: the schema makes instance 0 "the current value of the parameter or
    the first value in a container" (XTCE 1.3 schema,
    ``ParameterInstanceRefType``, line 1035; 1.2, line 998), and a parameter
    the packet doesn't hold has no first value in that container, so the
    current value applies; the Element Description agrees (660.1-G-2, 3.4.4,
    pp. 3-17 and 3-18). So ``all:tcsxtce-0`` refuses such an alarm or
    condition, as ``reject`` does.
