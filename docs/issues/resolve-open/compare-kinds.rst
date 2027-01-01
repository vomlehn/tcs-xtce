* - ``compare-kinds``
  - ``reject``
  - A comparison of two values of different kinds is refused as
    unsupported (`undefined 79`_), and so is one of two integers of
    different parameter or argument types, where the schema's "the same
    type" may mean the same type, not only the same kind.
* -
  - ``numeric``
  - An integer and a float are compared as their values are, exactly,
    not the integer rounded to a float; two integers of different types
    are compared as their values are. An integer of more than 64 bits
    with a float is refused as unsupported. Other kinds are refused as
    under ``reject``: no reading of them is reasonable, as XTCE gives no
    conversion between them. Source: tcs-xtce's own; the schema's "is
    assumed to be of the same type" (XTCE 1.3 schema,
    ``ComparisonCheckType``, line 4646) states an assumption, not a
    rule, and no text contradicts comparing two numbers.
* -
  - ``same-kind``
  - Two integers of different parameter or argument types are compared
    as their values are, as under ``numeric``; an integer with a float,
    and every other mix of kinds, is refused as under ``reject``. It is
    what tcs-xtce did before 1.0, with no option; ``tcsxtce-0`` takes
    it. Source: tcs-xtce's own behaviour before 1.0.
