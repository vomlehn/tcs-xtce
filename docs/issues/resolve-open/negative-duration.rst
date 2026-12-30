* - ``negative-duration``
  - ``reject``
  - A ``TransmissionConstraint``'s ``timeOut`` or a
    ``ParameterToSuspendAlarmsOn``'s ``suspenseTime`` below zero is
    refused as unsupported (`incomplete 37`_). It is the only resolution,
    as no reasonable reading exists (see `reading-incomplete-37`_).
    tcs-xtce 0 took it as given, which no reading gives, so
    ``tcsxtce-0`` takes ``reject`` too.
