45. .. _reading-undefined-45:

    **Static alarm ranges that don't nest** (`undefined 45`_). tcs-xtce
    doesn't check, and takes the most severe range the value violates;
    ``--resolve-open alarm-nesting:reject`` refuses ranges that don't
    nest.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open alarm-nesting:reject``); the reading above is
    ``alarm-nesting:most-severe``, which ``alarm-nesting:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too.
