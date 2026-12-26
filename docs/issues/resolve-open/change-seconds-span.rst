* - ``change-seconds-span``
  - ``reject``
  - A ``ChangeAlarmRanges`` of a change per second whose
    ``spanOfInterestInSeconds`` isn't 0 is refused as unsupported, as
    XTCE doesn't say which earlier sample the change is from, or whether
    it is divided by the span (`incomplete 30`_).
* -
  - ``per-second``
  - Not implemented: it needs storage nothing bounds (see
    `reading-incomplete-30`_). The change since the latest sample at
    least ``spanOfInterestInSeconds`` before, divided by the time
    between them.
