* - ``custom-alarm-level``
  - ``reject``
  - A ``CustomAlarm`` is refused as unsupported, as its algorithm returns
    a boolean and no level is given for ``true`` (`undefined 42`_).
* -
  - ``hook-level``
  - The application's hook for the alarm returns its level, 0 (normal) to
    5 (severe); a level above 5, or none, is an error. It was the default
    before 1.0; ``tcsxtce-0`` takes it.
    Source: tcs-xtce's own.
