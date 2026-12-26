44. .. _reading-undefined-44:

    ``minViolations`` **and** ``minConformance`` **with several levels**
    (`undefined 44`_). tcs-xtce: once an alarm is raised, every sample in
    alarm sets its level at once, higher or lower, a reading of
    tcs-xtce's own; each parameter has one state, which all its contexts
    share, each with its own counts. The readings differ on an alarm with
    ``minViolations`` above 1 that can raise more than one level, where
    the count may apply again at each change of level, and on one with
    ``minConformance`` above 1 that can, where it may apply when the
    level goes down to another that isn't normal, rather than only when
    the alarm clears; a ``CustomAlarm`` may give any level.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open alarm-level-change:reject``); the
    reading above is ``alarm-level-change:immediate``, which
    ``alarm-level-change:tcsxtce-0`` and ``all:tcsxtce-0`` give too.
