* - ``alarm-reevaluation``
  - ``reject``
  - An alarm whose ``AlarmConditions`` or ``ContextMatch`` reads
    another parameter that comes in a packet without the alarm's own,
    or a ``ValidityCondition`` that reads one coming in a packet without
    its parameter, is refused as unsupported, as XTCE doesn't say
    whether such an alarm or condition is evaluated again when that
    parameter is updated (`incomplete 17`_). The ``ValidityCondition``
    of a parameter no container holds never reaches the point, whatever
    it reads, as that parameter never comes in a packet. Nor does an
    alarm or ``ValidityCondition`` that reads an algorithm's output no
    container holds, as that output comes in no packet: it is judged
    once for each packet of its own parameter, at the point
    ``derivation-order`` gives (the user, 2026-12-31, Q-do-1).
* -
  - ``own-update``
  - The alarm is evaluated when its own parameter is updated, with the
    latest value of each parameter it reads, as XTCE says of a
    ``CustomAlarm``. In a packet that holds them all, this is the
    packet's values. Source: the XTCE 1.3 schema, by analogy.
* -
  - ``any-named``
  - The alarm is evaluated again on each update of a parameter it
    reads, too. Not implemented: it needs a processor (see
    `reading-incomplete-17`_).
* -
  - ``same-packet``
  - The alarm or ``ValidityCondition`` is evaluated only with values
    of the packet its own value comes in, when that packet is decoded:
    a parameter that packet doesn't hold has no value there, whatever
    the current value table holds, and the ``no-value-yet-`` point of
    the condition's context decides what it gives. It was the default
    before 1.0; ``tcsxtce-0`` takes it. Source: tcs-xtce's own.
