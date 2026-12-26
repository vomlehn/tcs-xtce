91. .. _reading-contradictory-91:

    **Whether a significance must be confirmed before sending**
    (`contradictory 91`_). By default tcs-xtce refuses, as unsupported,
    a meta-command that has a significance, a ``DefaultSignificance`` or
    a ``ContextSignificance``, its own or a base's (``--resolve-open
    significance-confirm:reject``). That is the narrowest refusal that
    leaves nothing to a reading: the readings differ on every default
    significance, whatever its level, and a context's stands in for the
    default while its context holds, which the sources don't settle
    either way. ``significance-confirm:confirm-required`` reports each
    significance as one that the commanding system must have confirmed
    before it sends the command, as the Element Description says;
    ``significance-confirm:confirm-optional`` reports it as one whose
    confirming the system decides, as the specification says. tcs-xtce
    sends no commands and has no confirming step of its own: it gives the
    reading with each significance, as ``Significance::confirm_required``
    in Rust, ``confirm_required`` in C's ``xtce_dyn_significance_info``
    and C++'s ``Significance``, and the ``confirm_required`` key in
    Python.
