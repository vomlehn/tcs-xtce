* - ``size-value``
  - ``reject``
  - A size, count or index from a float or an enumeration is refused
    as unsupported, as XTCE doesn't say what a size that isn't a whole
    number is (`undefined 71`_).
* -
  - ``whole-number``
  - The float's value, or the enumeration's integer value, adjusted,
    gives the size; decoding and encoding fail with ``BadSize`` unless
    it is a whole number from 0 to the size's largest.
