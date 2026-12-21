17. .. _reading-incomplete-17:

    **When an alarm that reads another parameter is evaluated again**
    (`incomplete 17`_). By default tcs-xtce refuses as unsupported an
    alarm whose ``AlarmConditions`` or ``ContextMatch`` reads a
    parameter that some packet holds without the alarm's own, naming
    both (``--resolve-open alarm-reevaluation:reject``); with
    ``--skip-unsupported`` the packet leaves the alarm out. Elsewhere
    every reading gives the same levels, and the alarm is evaluated as
    usual. Under ``alarm-reevaluation:same-packet``, tcs-xtce 0's
    reading, an alarm is evaluated when a packet holding its value is
    decoded, with that packet's values; ``alarm-reevaluation:tcsxtce-0``
    and ``all:tcsxtce-0`` give it too. Under
    ``alarm-reevaluation:own-update`` it is evaluated when its own
    parameter is updated, with the latest value of each other parameter,
    as XTCE says of a ``CustomAlarm``; in a packet that holds them all
    that is the packet's values, which is all tcs-xtce evaluates, so it
    gives what ``same-packet`` does. ``alarm-reevaluation:any-named``,
    evaluating the alarm again whenever a parameter it reads is
    updated, is refused as not implemented: in a packet without the
    alarm's own value it needs that value from an earlier packet. Under
    every reading, an alarm that reads a parameter its packet doesn't
    hold is unsupported, as before (see Alarms under `Supported XTCE`_).
