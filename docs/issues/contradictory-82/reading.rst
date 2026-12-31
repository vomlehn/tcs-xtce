82. .. _reading-contradictory-82:

    **Which of an alarm's contexts gives its level** (`contradictory
    82`_). Under ``--resolve-open context-alarms:first-active``,
    tcs-xtce 0's reading, the first ``ContextAlarm`` whose
    ``ContextMatch`` holds gives the level, and the ``DefaultAlarm`` only
    when none holds, as the Green Book's 4.3.2.3.2 (p. 4-46) says, "The
    first context to evaluate to 'true' is used", and as the schema has
    the contexts processed "in list order". Under
    ``context-alarms:most-severe`` the level is the most severe that any
    context whose ``ContextMatch`` holds gives, as the Green Book's
    4.3.2.3.4 (p. 4-53) has them "all ... evaluated to determine if they
    are active"; the default applies only when none holds. Under
    ``context-alarms:fall-through``, when a context whose
    ``ContextMatch`` holds raises no level, the next such context is
    tried, and then the default, as the same 4.3.2.3.4 goes on: "if none
    of them are active or in the alarm state, the default alarm should be
    considered next". A monitored parameter's ``minViolations`` and
    ``minConformance`` are those of the definition whose level is given:
    under ``most-severe``, the first of those giving the most severe
    level; under ``fall-through``, the last one tried. Under every
    reading, a disabled ``ContextAlarm`` (``disabled="true"``) whose
    ``ContextMatch`` holds, and that the search reaches, ends the search
    with no alarm, as the XTCE 1.3 schema's annotation of ``disabled``
    has it cut short the remaining contexts and the default: so under
    ``most-severe`` it gives no alarm even when other contexts whose
    matches hold raise levels, and under ``fall-through`` neither the
    contexts after it nor the default are tried. Whether one whose match
    doesn't hold does too is `ambiguous 14`_.

    By default tcs-xtce refuses as unsupported an alarm the readings may
    give different levels (``--resolve-open context-alarms:reject``): one
    with an enabled ``ContextAlarm`` and a ``DefaultAlarm``, as
    ``fall-through`` alone goes on to the default when the context raises
    nothing, and one with two ``ContextAlarm`` elements whose
    ``ContextMatch`` may hold at once, the first of them enabled. A
    disabled context whose match holds gives no alarm under every
    reading, so it is accepted with a default, and before another
    context. Two can't hold at once, and are accepted, when their
    comparisons of some one parameter with constants leave no value
    that meets them all, as contexts chosen by a mode do, or ranges that
    don't overlap: the test `reading-undefined-24`_ describes. tcs-xtce
    looks no further, so other criteria that exclude each other are
    refused too. The reading of tcs-xtce 0 is
    ``context-alarms:first-active``, which ``context-alarms:tcsxtce-0``
    and ``all:tcsxtce-0`` give too.

    An XTCE 1.2 ``ContextAlarm`` that defines no alarm, in a type whose
    ``DefaultAlarm`` defines one, is refused as unsupported by default
    (``--resolve-open empty-context-alarm:reject``; see `Reading XTCE
    1.2`_), as XTCE 1.2 doesn't say what it gives when its context
    matches. ``empty-context-alarm:no-alarm`` reads it as XTCE 1.3 does
    a ``ContextAlarm`` that defines no alarm (the user, 2026-12-31,
    Q-eca-1): where its context matches it raises no level, so under
    ``first-active`` the value is in no alarm and nothing after it is
    consulted, under ``most-severe`` the ``DefaultAlarm`` isn't consulted
    and any other matching context's level stands, and under
    ``fall-through`` the later matching contexts and then the
    ``DefaultAlarm`` are tried. ``empty-context-alarm:default-alarm``
    gives it the ``DefaultAlarm``'s conditions, and it is then evaluated
    as any other context.
