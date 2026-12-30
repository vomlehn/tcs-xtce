* - ``start-level-value``
  - ``reject``
  - A stream whose ``pcmType`` is ``NRZM`` or ``NRZS`` is refused as
    unsupported, as XTCE doesn't give the level its first bit is
    decoded against (`undefined 29`_). tcs-xtce 0 took 0, so
    ``tcsxtce-0`` takes ``zero``.
* -
  - ``zero``
  - The starting level is 0. Source: tcs-xtce 0, which read it so.
* -
  - ``one``
  - The starting level is 1. Source: the other level a line can start
    at, as XTCE names neither.
