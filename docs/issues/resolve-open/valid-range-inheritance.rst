* - ``valid-range-inheritance``
  - ``reject``
  - An integer or float argument type with a ``ValidRangeSet``, whose
    base type has one with ranges, is rejected, as its ranges replace
    its base type's by one reading, come before them by another and
    bound them by a third (`contradictory 81`_).
* -
  - ``intersect``
  - Its ranges further bound its base type's: a value is valid where it
    lies in one of its ranges and in one of its base type's; a type
    none of whose ranges overlaps any of its base type's is refused as
    invalid, and one whose ranges apply to calibrated values where its
    base type's apply to raw ones, or the other way, as unsupported,
    as under ``prepend``. Source: the XTCE 1.1 schema, the annotation of
    ``IntegerArgumentType``'s and ``FloatArgumentType``'s
    ``ValidRangeSet`` (lines 903 and 925), "Used to further bound
    argument values inside the ValidRange for the overall Data
    Type".
* -
  - ``override``
  - Its ranges replace its base type's. Source: the Green Book, Table
    4-2 (p. 4-19), through 4.4.4.2 (p. 4-161). It was the default
    before 1.0; ``tcsxtce-0`` takes it.
* -
  - ``prepend``
  - Its ranges come before its base type's, and a value in any of them
    is valid; a type whose ranges apply to calibrated values where its
    base type's apply to raw ones, or the other way, is refused as
    unsupported, as one set's ranges would be checked against the
    other kind of value. Source: the Green Book, 4.4.4.2 (p. 4-161).
