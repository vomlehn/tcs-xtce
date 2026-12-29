* - ``no-value-yet-context``
  - ``reject``
  - An alarm's ``ContextMatch`` that reads from the current value table
    a parameter with no ``initialValue``, which may have no value yet,
    is refused as unsupported (`undefined 129`_).
* -
  - ``not-evaluated``
  - While the table has no value of the parameter, no alarm context is
    judged, and the value has no alarm level, counted by no monitor.
* -
  - ``false``
  - The comparison doesn't hold: the next context, or the default
    alarm, applies.
* -
  - ``true``
  - The comparison holds.
