* - ``periodic-rate-value``
  - ``reject``
  - An ``OnPeriodicRateTrigger`` whose ``fireRateInSeconds`` is 0,
    negative, ``NaN`` or ``INF`` is refused as unsupported (`incomplete
    38`_). It is the only resolution, as no reasonable reading exists
    (see `reading-incomplete-38`_). tcs-xtce 0 ignored it, which no
    reading gives, so ``tcsxtce-0`` takes ``reject`` too.
