* - ``multi-range-outside``
  - ``reject``
  - An ``AlarmMultiRanges`` that leaves a value its type can hold in no range
    is rejected: for an integer, any value its encoding holds; for a float,
    any value.
* -
  - ``normal``
  - A value in no range is normal, as the schema's picture of the
    inside form draws the values beyond its ranges, "+normal" (XTCE 1.3
    schema, ``MultiRangeType/@rangeForm``, line 6162), against its words
    that such values are "non-normal" (lines 5837 and 5844).
* -
  - ``watch``
  - A value in no range of an ``AlarmMultiRanges``, which the schema says is
    "non-normal", is at watch (`undefined 43`_). It was the default before
    1.0; ``tcsxtce-0`` takes it.
* -
  - ``warning``, ``distress``, ``critical``, ``severe``
  - It is at that level.
