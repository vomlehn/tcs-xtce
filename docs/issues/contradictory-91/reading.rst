91. .. _reading-contradictory-91:

    **Whether a significance must be confirmed before sending**
    (`contradictory 91`_). tcs-xtce reads a significance, a
    ``DefaultSignificance`` or a ``ContextSignificance``, as saying
    nothing of whether a command must be confirmed before it is sent:
    that is left to the commanding system, which may ask for it at the
    levels it chooses. The run-time codec reports each significance as
    data, with no flag for confirming.

    Why no option: the specification and both annotations, of
    ``DefaultSignificance`` and of ``ContextSignificanceList``, say a
    command and control system "may require" a confirmation for commands
    "with certain levels" (XTCE 1.3 specification, 6.1.3.2.5, p. 15; XTCE
    1.3 schema, lines 2071 and 2076), which makes confirming the
    system's choice; ``ConsequenceLevelType``'s ``critical`` says such a
    command "may be implemented with a secondary confirmation" (line
    5994). Only the Element Description has every command with a
    ``DefaultSignificance`` be confirmed (660.1-G-2, 4.4.5.3.1, p. 4-170,
    and 4.4.5.3.3.1, p. 4-171), and it is informative: where it
    contradicts the normative text, the normative text is followed. Read
    as a description of what a confirming system confirms, it agrees
    with the normative text, with the same result. The ``--resolve-open``
    issue ``significance-confirm``, with its ``reject`` and
    ``confirm-required`` readings, is gone, and so is the
    ``confirm_required`` field its reading was reported in.
