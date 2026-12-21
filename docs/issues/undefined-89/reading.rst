89. .. _reading-undefined-89:

    **A context's run of alarm samples while another context applies**
    (`undefined 89`_). tcs-xtce has no reading yet. The issue arises
    only under ``--resolve-open alarm-context-count:count-per-context``,
    a reading of `contradictory 83`_ that is not implemented (see `Not
    implemented`_); it comes with ``--resolve-open
    context-run:reject|pause|reset``. By default,
    ``context-run:reject``, an alarm is to be refused as unsupported
    where it has more than one definition (two or more ``ContextAlarm``
    elements, or a ``ContextAlarm`` and a ``DefaultAlarm``) and any of
    them has ``minViolations`` or ``minConformance`` above 1, as only
    there do the readings differ: a definition whose counts are all 1
    never has a run longer than one sample. Under ``context-run:pause``
    a definition's run keeps its count while another definition judges
    the samples, and goes on from it when its context applies again;
    under ``context-run:reset`` it starts again from zero each time its
    context applies again. Both are tcs-xtce's own readings, as XTCE
    says nothing of it.
