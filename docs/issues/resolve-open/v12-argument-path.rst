* - ``v12-argument-path``
  - ``reject``
  - An XTCE 1.2 argument reference that is a path, in an
    ``ArgumentAssignment``'s ``argumentName`` or an ``ArgumentRefEntry``'s
    or ``ArrayArgumentRefEntry``'s ``argumentRef``, is refused as
    unsupported: arguments aren't a ``SpaceSystem``'s members, XTCE 1.2
    never says what such a path names, and tcs-xtce has no reading of it
    (`undefined 162`_).
