* - ``check-window-start``
  - ``reject``
  - A ``CheckWindow`` without ``timeToStartChecking`` is refused as
    unsupported, as the schema gives it no default (`undefined 144`_).
* -
  - ``window-origin``
  - Checking starts at the window's origin, the time
    ``timeWindowIsRelativeTo`` names: the start is reported as ``PT0S``.
