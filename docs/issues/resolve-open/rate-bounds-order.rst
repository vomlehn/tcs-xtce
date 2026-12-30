* - ``rate-bounds-order``
  - ``reject``
  - A container whose ``DefaultRateInStream`` or a ``RateInStream`` has
    a ``minimumValue`` above its ``maximumValue`` is refused as
    unsupported (`undefined 192`_). It is the only resolution, as no
    reasonable reading exists (see `reading-undefined-192`_). tcs-xtce 0
    ignored the rates, which no reading gives, so ``tcsxtce-0`` takes
    ``reject`` too.
