* - ``path-scope``
  - ``reject``
  - A relative path that names nothing from the SpaceSystem the
    reference is in, but something from one that encloses it, is
    refused as unsupported (`undefined 91`_).
* -
  - ``exact``
  - It names only what it points to from the SpaceSystem the reference
    is in. Source: the Element Description, 3.3.1 b. It was the default
    before 1.0; ``tcsxtce-0`` takes it.
* -
  - ``upward``
  - It is looked for from the SpaceSystem the reference is in, then
    from each enclosing one in turn, as ``name-scope:upward`` looks for
    an unqualified name. Source: Yamcs.
