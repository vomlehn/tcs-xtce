82. .. _reading-contradictory-82:

    **Which of an alarm's contexts gives its level** (`contradictory
    82`_). The first ``ContextAlarm`` whose ``ContextMatch`` holds gives
    the level, and the ``DefaultAlarm`` only when none holds, whatever
    level that context gives, none included. A monitored parameter's
    ``minViolations`` and ``minConformance`` are those of the definition
    that gives the level. A disabled ``ContextAlarm``
    (``disabled="true"``) whose ``ContextMatch`` holds gives no alarm, as
    the XTCE 1.3 schema's annotation of ``disabled`` has it cut short the
    remaining contexts and the default; whether one whose match doesn't
    hold does too is `ambiguous 14`_.

    Why no option: the schema settles it. Each parameter type's
    ``ContextAlarmList`` says a context in effect "takes precedence over
    the default alarms" and, of several in effect, "the first one that
    appears will take precedence" (XTCE 1.3 schema, lines 988, 1009,
    1233 and 1254; XTCE 1.2 schema, lines 951, 972, 1196 and 1217), and
    a context is in effect when its ``ContextMatch`` holds. The Green
    Book agrees: "The first context to evaluate to 'true' is used"
    (660.1-G-2, 4.3.2.3.2, p. 4-47). Its 4.3.2.3.4 (p. 4-53) is about
    finding which contexts are active, not about how their levels
    combine. Earlier versions had a ``--resolve-open`` option,
    ``context-alarms``, which refused by default an alarm the readings
    could give different levels; its reading ``first-active``, tcs-xtce
    0's, is what tcs-xtce now always does, and its readings
    ``most-severe`` and ``fall-through`` are gone, with
    ``context-held-alarm`` (`incomplete 34`_), which only
    ``fall-through`` reached.

    An XTCE 1.2 ``ContextAlarm`` that defines no alarm, in a type whose
    ``DefaultAlarm`` defines one, is read as XTCE 1.3 reads a
    ``ContextAlarm`` that defines no alarm (the user, 2026-12-31,
    Q-eca-1): where its context matches the value is in no alarm and
    nothing after it is consulted. A matching context "takes precedence
    over the default alarms", and a true match "enables the use of this
    alarm definition" (XTCE 1.2 schema, line 5783), the context's own,
    so it isn't given the default's. Earlier versions had a
    ``--resolve-open`` option for it, ``empty-context-alarm``; its
    reading ``no-alarm`` is what tcs-xtce now always does, and its
    reading ``default-alarm`` is gone.
