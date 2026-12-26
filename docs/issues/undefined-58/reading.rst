58. .. _reading-undefined-58:

    **Which SpaceSystem an inherited Interlock holds back**
    (`undefined 58`_). A meta-command's own ``Interlock`` without
    ``scopeToSpaceSystem`` holds back its own SpaceSystem. One inherited
    from a base meta-command in another SpaceSystem is rejected;
    ``--resolve-open interlock-scope:defining`` takes the base's
    SpaceSystem, and ``issuing`` the derived meta-command's, as for
    `reading-undefined-54`_.
