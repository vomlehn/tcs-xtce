54. .. _reading-undefined-54:

    **Which SpaceSystem an inherited significance puts at risk**
    (`undefined 54`_). A meta-command's own ``Significance`` without
    ``spaceSystemAtRisk`` puts its own SpaceSystem at risk. One inherited
    from a base meta-command in another SpaceSystem is rejected;
    ``--resolve-open space-system-at-risk:defining`` takes the base's
    SpaceSystem, and ``issuing`` the derived meta-command's. A base in
    the same SpaceSystem needs neither.
