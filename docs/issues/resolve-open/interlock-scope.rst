* - ``interlock-scope``
  - ``reject``
  - A meta-command that inherits an ``Interlock`` without
    ``scopeToSpaceSystem`` from a base meta-command in another
    SpaceSystem is rejected, as which SpaceSystem "contains this
    MetaCommand" there XTCE doesn't say (`undefined 58`_).
* -
  - ``defining``
  - The base's SpaceSystem, which gives the ``Interlock``.
* -
  - ``issuing``
  - The derived meta-command's SpaceSystem, whose sending sets it.
