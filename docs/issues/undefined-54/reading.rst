54. .. _reading-undefined-54:

    **Which SpaceSystem an inherited significance puts at risk**
    (`undefined 54`_). A meta-command's own ``Significance`` without
    ``spaceSystemAtRisk`` puts its own SpaceSystem at risk. One inherited
    from a base meta-command in another SpaceSystem is rejected;
    ``--resolve-open space-system-at-risk:defining`` takes the base's
    SpaceSystem, and ``issuing`` the derived meta-command's. A base in
    the same SpaceSystem needs neither. Only a significance in force is
    inherited, as the Element Description's Table 4-20 gives them: a
    base's ``DefaultSignificance`` that the derived meta-command's own
    overrides puts no SpaceSystem at risk, and is never refused here;
    an inherited ``DefaultSignificance`` that is in force, and every
    inherited ``ContextSignificance``, can be.
