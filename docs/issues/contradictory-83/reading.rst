83. .. _reading-contradictory-83:

    **Whether a run of alarm samples crosses a change of context**
    (`contradictory 83`_). Under ``--resolve-open
    alarm-context-count:one-count``, tcs-xtce 0's reading, the run-time
    codec and the generated code keep one count of samples in a row per
    parameter, shared by every alarm definition: a run that one context
    began goes on when another context, or the default, judges the next
    sample, against the ``minViolations`` and ``minConformance`` of the
    definition whose level is given. That follows the Green Book's
    4.3.2.3.3.1 (p. 4-49): "the number of successive violations that must
    occur before the Parameter is in the alarm state". Its 4.3.2.3.4 (p.
    4-53) gives each context alarm a state of its own instead: "if none
    of them are active or in the alarm state"; that reading is not built
    yet (see `Not implemented`_).

    By default tcs-xtce refuses as unsupported a parameter type whose
    alarm has more than one definition (two or more ``ContextAlarm``
    elements, or a ``ContextAlarm`` and a ``DefaultAlarm``) where any of
    them has ``minViolations`` or ``minConformance`` above 1, as only
    there do the readings differ (``--resolve-open
    alarm-context-count:reject``). The reading of tcs-xtce 0 is
    ``alarm-context-count:one-count``, which
    ``alarm-context-count:tcsxtce-0`` and ``all:tcsxtce-0`` give too.
