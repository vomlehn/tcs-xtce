* - ``change-inside-order``
  - ``reject``
  - A ``ChangeAlarmRanges`` of the inside form with more than one range
    is refused as unsupported, as the schema orders a change alarm's
    ranges for the outside form only (`incomplete 29`_).
* -
  - ``outside-only``
  - The order is the outside form's alone: an inside change alarm's
    ranges are read as ``AlarmRangesType``'s inside form nests them,
    the most severe range that holds the change giving the level. It
    was the default before 1.0; ``tcsxtce-0`` takes it.
