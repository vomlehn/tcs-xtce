27. .. _reading-incomplete-27:

    **Whether a base meta-command's significance adds to its own**
    (`incomplete 27`_). tcs-xtce follows the Element Description's Table
    4-20 (4.4.5.2.3.4, p. 4-164). ``Mission::default_significance`` gives
    the significance that holds by default: the meta-command's own
    ``DefaultSignificance``, else its nearest base's, which overrides the
    others; ``Mission::default_significances`` gives that one too, or
    none. ``Mission::significance`` reports every significance along the
    chain of base meta-commands, each marked with the meta-command that
    gives it, the meta-command's own first and then each base's in turn,
    so that its own context significances come before its bases', as the
    table's "prefixed to parent's content" has them. The C bridge
    (``xtce_dyn_default_significance``,
    ``xtce_dyn_default_significance_count`` and
    ``xtce_dyn_default_significance_at``), the C++ wrapper and the Python
    bridge give the same. No order of the levels is needed, which XTCE
    doesn't give (`contradictory 63`_); judging the contexts is the
    application's.

    Why no option: the specification and the schemas leave the point
    open, and the Element Description settles it, as `Where the Element
    Description settles a point`_ says. Earlier versions had a
    ``--resolve-open`` option for it, ``significance-inheritance``, which
    refused a meta-command with more than one ``DefaultSignificance`` on
    its chain by default; its reading ``override``, tcs-xtce 0's, is what
    tcs-xtce now always does.
