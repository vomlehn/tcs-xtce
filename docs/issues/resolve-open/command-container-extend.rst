* - ``command-container-extend``
  - ``reject``
  - A ``CommandContainerSet`` container that extends a meta-command's
    ``CommandContainer`` is refused as unsupported
    (`contradictory 23`_).
* -
  - ``own-arguments``
  - A command that includes or extends it holds that
    ``CommandContainer`` first, its argument entries taken as the
    command's own arguments of the same names (see
    `reading-contradictory-23`_). Source: the Element Description
    (4.4.6.2, p. 4-181), which calls it legal.
