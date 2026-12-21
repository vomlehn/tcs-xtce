74. .. _reading-contradictory-74:

    **Whether a base meta-command's significance adds to its own**
    (`contradictory 74`_). tcs-xtce reports every significance along the
    chain of base meta-commands, the derived command's own first, each
    marked with the meta-command that gives it, so the application may
    read either way. ``Mission::default_significance`` gives the Element
    Description's reading of the default: the command's own
    ``DefaultSignificance``, else its nearest base's.
    ``Mission::default_significances`` gives the defaults as
    ``--resolve-open significance-inheritance`` reads them: under
    ``override``, the Element Description's reading, that one alone;
    under ``additive``, the specification's, every
    ``DefaultSignificance`` on the chain, the command's own first. The C
    bridge (``xtce_dyn_default_significance_count`` and
    ``xtce_dyn_default_significance_at``, which give each one's place
    among ``xtce_dyn_significance``'s), the C++ wrapper and the Python
    bridge (``default_significances``) give the same. No order of the
    levels is needed, which XTCE doesn't give (`contradictory 63`_);
    deciding what several defaults mean together is the application's.

    By default tcs-xtce refuses a meta-command with more than one
    ``DefaultSignificance`` on its chain of bases as unsupported
    (``--resolve-open significance-inheritance:reject``), where the
    readings differ; ``significance-inheritance:override``, the reading
    of tcs-xtce 0's ``default_significance``, is what
    ``significance-inheritance:tcsxtce-0`` and ``all:tcsxtce-0`` give.
    Every significance is reported under each reading.
