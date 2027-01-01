14. .. _reading-ambiguous-14:

    **What** ``disabled`` **cuts short** (`ambiguous 14`_). The XTCE 1.3
    schema's annotation of ``disabled`` (on ``AlarmType``, the only
    source that speaks of it) has a disabled alarm definition leave the
    parameter's alarm empty and cut short the context matches after it
    and the default, so that no alarm is active. So a disabled
    ``ContextAlarm`` whose ``ContextMatch`` holds, the first to hold
    (`contradictory 82`_), ends the search with no alarm. What the annotation leaves open is whether a
    disabled context whose own ``ContextMatch`` doesn't hold cuts short
    the rest too. tcs-xtce: it disables the parameter's alarm only when
    it is chosen, the first context in list order whose ``ContextMatch``
    holds;
    ``--resolve-open alarm-disabled:reached`` disables it whenever the
    search reaches the disabled context, whether or not its match holds.
    A context is reached when it is evaluated, in list order, before the
    search ends: under ``first-active`` when no context before it holds,
    under ``fall-through`` when none before it that holds raises a level,
    and under ``most-severe`` always, as that search evaluates every
    context; so under ``most-severe`` and ``reached``, a disabled
    context anywhere in the list disables the parameter's alarm.
    Disabled, no alarm is active, so the definition's ``minViolations``
    and ``minConformance`` count as 1, and a level raised before clears
    at once.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open alarm-disabled:reject``): a disabled
    context followed by another context or a default, or, under
    ``most-severe``, in a list with another context or a default. The
    reading above is
    ``alarm-disabled:chosen``, which ``alarm-disabled:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too.
