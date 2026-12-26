* - ``bcd-bits``
  - ``reject``
  - BCD and packed BCD whose size isn't a multiple of 4 bits are refused
    as unsupported (`undefined 11`_). It is the only resolution, as a
    reading would cost too much (see `reading-undefined-11`_). Source:
    tcs-xtce's own, as no document gives such a size a layout.
