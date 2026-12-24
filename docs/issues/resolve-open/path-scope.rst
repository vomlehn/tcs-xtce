* - ``path-scope``
  - ``upward``
  - A relative path that names nothing from the SpaceSystem the
    reference is in is looked for from each enclosing SpaceSystem in
    turn, nearest first, as ``name-scope:upward`` looks for an
    unqualified name (`undefined 91`_). The default, though ``reject``
    is offered, by the user's decision, against the Element
    Description, which reads as ``exact``; a note asks the XTCE
    committee to settle it. Before 1.0 the default was ``exact``, and
    ``tcsxtce-0`` takes that. Source: Yamcs.
* -
  - ``exact``
  - It names only what it points to from the SpaceSystem the reference
    is in. Source: the Element Description, 3.3.1 b.
* -
  - ``reject``
  - A relative path that names nothing from the SpaceSystem the
    reference is in, but something from one that encloses it, is
    refused as unsupported.
