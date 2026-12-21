* - ``compare-kinds``
  - ``reject``
  - A comparison of two values of different kinds is refused as
    unsupported (`undefined 79`_). It is the only resolution, as no
    reading is reasonable: XTCE assumes both are of one type and gives
    no conversion between kinds.
