66. .. _reading-contradictory-66:

    **Inheriting constraints, verifiers and parameters to set** (`contradictory
    66`_). A derived meta-command's own Complete verifiers are added after
    its base's, a Complete verifier of the same name as a base's kept
    beside it; its own verifier of any other stage, an Execution verifier
    too, takes the place of the base's verifiers of that stage; and a
    stage only one of them gives is kept. The verifiers come in the
    schema's order of stages. Yamcs keeps the base's verifier of a stage
    and drops the derived command's, and keeps only the first of several
    Complete verifiers with no names, taking a named verifier's stage to
    be its name; ``--match-implementation verifier-inheritance:yamcs``
    copies it. tcs-xtce reports transmission constraints and parameters to
    set as data (see Sending a command under `Supported XTCE`_): a
    meta-command's transmission constraints combine with its bases' as
    `reading-contradictory-90`_ says, and its parameters to set as
    `reading-contradictory-75`_ says.

    Why no option: on the order, every normative text says the derived
    command's entries are appended: the specification ("added to" the
    base's Complete verifiers, XTCE 1.3, 6.1.3.2.8, p. 15) and the
    schema (``VerifierSetType``, XTCE 1.3 schema, line 2422); only the
    informative Element Description's Table 4-20 puts them first, and
    where it contradicts the normative text, the normative text is
    followed. That also keeps a same-named Complete verifier: "added to"
    leaves both in the list, where Table 4-20 alone overrides the
    base's. On Execution verifiers the normative texts disagree, the
    specification letting every kind but Complete override ("All others
    will override", 6.1.3.2.8) and the schema appending Execution
    verifiers too (line 2422); the Element Description sides with the
    specification, accruing Complete verifiers alone (660.1-G-2, Table
    4-20, p. 4-165), and so tcs-xtce follows it. The ``--resolve-open``
    issue ``verifier-inheritance``, with its ``reject``,
    ``base-first-all``, ``base-first-complete`` and
    ``own-first-complete`` readings, is gone; ``base-first-complete`` is
    what tcs-xtce does.
