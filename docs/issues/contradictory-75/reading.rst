75. .. _reading-contradictory-75:

    **Where a base meta-command's parameters to set go**
    (`contradictory 75`_). A derived meta-command's parameters to set are
    appended to its base's, the furthest base's first. A derived
    command's entry for a parameter that a base also sets overrides the
    base's: the base's is dropped, and the derived command's stays among
    its own, after all the base's.

    Why no option: "New Parameters to Set are appended to the Base
    Command list", the specification says (XTCE 1.3, 6.1.3.2.9, p. 15),
    and the schema says the same (XTCE 1.3 schema, line 2282); only the
    informative Element Description's Table 4-20 puts them first
    (660.1-G-2, p. 4-165), and where it contradicts the normative text,
    the normative text is followed. The normative texts say nothing of
    two entries for one parameter, and there Table 4-20, which says the
    derived command's overrides the base's, is followed; being the
    derived command's entry, it is appended with the rest of them, as
    no text keeps it in the place of the base's. The ``--resolve-open``
    issue ``parameter-to-set-inheritance``, with its ``reject``,
    ``base-first-in-place`` and ``own-first-replace`` readings, is gone;
    ``base-first-moved`` is what tcs-xtce does.
