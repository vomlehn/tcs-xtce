42. .. _reading-incomplete-42:

    **Context alarms, no DefaultAlarm, and no context in effect**
    (`incomplete 42`_). By default tcs-xtce refuses as unsupported an
    alarm with a ``ContextAlarmList`` and no ``DefaultAlarm``
    (``--resolve-open context-none-active:reject``), unless its contexts
    always match: as far as tcs-xtce can tell, where one context compares
    a value that is never absent with a constant by ``==`` and another
    compares it with the same constant by ``!=``, as for `undefined 94`_.
    Contexts that cover every value in some other way, such as by ranges,
    are refused all the same. Under ``alarm-disabled:reached`` a disabled
    context that the search reaches stands in for the default
    (`reading-ambiguous-14`_), so the point doesn't arise there.

    Under ``context-none-active:normal``, tcs-xtce 0's reading, a value
    none of whose contexts hold has the level normal, as if a definition
    had found nothing wrong: a monitored value's sample counts as one in
    limits, towards clearing an alarm raised before, with a
    ``minConformance`` of 1. ``context-none-active:tcsxtce-0`` and
    ``all:tcsxtce-0`` give it too.

    Under ``context-none-active:no-level`` such a value has no level:
    ``alarms()`` gives it none (in C ``XTCE_PK_ABSENT``), and the monitor
    records the sample, for change ranges to look back on, but doesn't
    count it, so it neither raises nor clears an alarm, and the run of
    samples towards a ``minViolations`` or ``minConformance`` waits for the
    next sample that a context judges. A context whose criteria hold,
    disabled or not, is a context in effect, whatever level it gives,
    under every reading of `contradictory 82`_. Yamcs 5.14.2 gives such a
    value no monitoring result too, but its alarm server takes the value
    as in limits, counting it towards clearing an alarm already raised,
    which ``no-level`` doesn't.

    The run-time codec, and the generated Rust, C and Python, read all
    three alike.
