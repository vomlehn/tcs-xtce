* - ``derived-encoding``
  - ``reject``
  - Under ``base-type-merge:table-rules``, a type whose data encoding
    differs from its base type's, apart from its calibrators and
    transform algorithms, or that gives one where its base type has
    none, is refused as unsupported (`contradictory 9`_).
* -
  - ``keep-base``
  - Its data encoding is ignored, with a warning, but for its
    calibrators and transform algorithms: its base type's is used, and
    where its base type has none it has none either. Source: the
    Element Description, Table 4-1 (p. 4-18), "cannot be overridden or
    changed by the child". It was the default before 1.0 for an
    encoding that differs; ``tcsxtce-0`` takes it there, and refuses
    one where the base type has none, as tcs-xtce 0 did.
