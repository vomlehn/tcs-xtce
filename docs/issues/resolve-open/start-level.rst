* - ``start-level``
  - ``reject``
  - An NRZ-M or NRZ-S stream whose levels are inverted, by its
    ``inverted="true"`` or its ``AutoInvert`` under ``--resolve-open
    invert-target:levels``, is refused as unsupported, as XTCE doesn't
    say whether the starting level its first bit is decoded against is
    inverted with the other levels (`undefined 184`_). tcs-xtce 0 left
    it 0 after the inversion, so ``tcsxtce-0`` takes
    ``after-inversion``.
* -
  - ``after-inversion``
  - The starting level is 0 once the levels are inverted, which the
    inversion leaves as it is: inverting the levels changes the stream's
    first bit, and no other. Source: tcs-xtce 0, which read
    ``inverted`` so.
* -
  - ``before-inversion``
  - The starting level is 0 as the line gives it, a level like the
    others, which the inversion inverts with them, and which an
    ``InvertAlgorithm`` is given too: inverting the levels changes no
    bit. Source: the starting level as the level of the line before the
    stream's first, which the line's inversion inverts as it does every
    level.
