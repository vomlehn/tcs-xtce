13. .. _reading-ambiguous-13:

    **Inclusive bounds of alarm ranges** (`ambiguous 13`_). tcs-xtce
    follows the Element Description: outside, an inclusive bound is in
    alarm. ``--resolve-open alarm-bounds:bound-normal`` takes a range as ``[min,
    max]``, as Yamcs does, so a value at an inclusive bound is normal.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open alarm-bounds:reject``); the reading above is
    ``alarm-bounds:bound-in-alarm``, which ``alarm-bounds:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too.
