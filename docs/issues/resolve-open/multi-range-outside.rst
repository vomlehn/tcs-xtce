* - ``multi-range-outside``
  - ``reject``
  - An ``AlarmMultiRanges`` that leaves a value its type can hold in no range
    is rejected: for an integer, any value its encoding holds; for a float,
    any value.
* -
  - ``watch``
  - A value in no range of an ``AlarmMultiRanges``, which the schema says is
    "non-normal", is at watch (`undefined 43`_). It was the default before
    1.0; ``tcsxtce-0`` takes it.
* -
  - ``warning``, ``distress``, ``critical``, ``severe``
  - It is at that level. Normal isn't offered, as the schema says
    such a value isn't normal.
