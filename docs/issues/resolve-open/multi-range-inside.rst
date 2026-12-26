* - ``multi-range-inside``
  - ``reject``
  - An ``AlarmMultiRanges`` with a range of the outside form whose
    middle, between its minimum and maximum, holds a value its type can
    have that no other range covers is rejected (`ambiguous 26`_).
* -
  - ``normal-inside``
  - That middle is normal, where no other range raises it. Source: the
    schema's note on ``rangeForm``.
* -
  - ``unspecified-inside``
  - That middle is in no range, at the level ``multi-range-outside``
    chooses. It was the default before 1.0; ``tcsxtce-0`` takes it.
    Source: the schema's note on ``AlarmMultiRanges``.
