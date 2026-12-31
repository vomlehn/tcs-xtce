* - ``interlock-progress-queued``
  - ``reject``
  - An ``Interlock`` with a ``verificationProgressPercentage`` and
    ``verificationToWaitFor`` ``queued`` is refused as unsupported
    (`contradictory 93`_). It is the only resolution, as no reasonable
    reading exists (see `reading-contradictory-93`_). tcs-xtce 0 took it
    as given, which no reading gives, so ``tcsxtce-0`` takes ``reject``
    too.
