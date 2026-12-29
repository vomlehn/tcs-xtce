* - ``no-value-yet-validity``
  - ``reject``
  - A ``ValidityCondition`` that reads from the current value table a
    parameter with no ``initialValue``, which may have no value yet, is
    refused as unsupported (`undefined 129`_).
* -
  - ``not-evaluated``
  - While the table has no value of the parameter, the value's
    validity is left unjudged.
* -
  - ``false``
  - The condition doesn't hold, so the value is invalid.
* -
  - ``true``
  - The condition holds, so the value is valid.
