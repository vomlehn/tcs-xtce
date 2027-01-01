* - ``change-sign``
  - ``reject``
  - A time's ``ChangePerSecondAlarmRanges`` range that isn't symmetric
    about zero is refused as unsupported (`contradictory 27`_). A
    ``ChangeAlarmRanges`` compares the change's absolute value under
    every reading.
* -
  - ``signed``
  - The signed change is compared with a time's ranges as given. It was
    the default before 1.0; ``tcsxtce-0`` takes it. Source: the Element
    Description's examples (4.3.2.3.7.4, p. 4-61, and 4.3.2.3.7.5,
    p. 4-62).
* -
  - ``absolute``
  - The change's absolute value is compared with a time's ranges, as a
    ``ChangeAlarmRanges``' is; a range with a negative bound that isn't
    symmetric about zero is refused as unsupported. Source: the schema's
    ``ChangeAlarmRangesType``, carried over (the user, 2026-12-23).
