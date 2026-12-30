* - ``negative-duration``
  - ``reject``
  - A ``TransmissionConstraint``'s ``timeOut`` or a
    ``ParameterToSuspendAlarmsOn``'s ``suspenseTime`` below zero is
    refused as unsupported (`undefined 190`_). It is the only resolution,
    as no reasonable reading exists (see `reading-undefined-190`_).
    tcs-xtce 0 took it as given, which no reading gives, so
    ``tcsxtce-0`` takes ``reject`` too.
