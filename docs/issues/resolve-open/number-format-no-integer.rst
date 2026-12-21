* - ``number-format-no-integer``
  - ``reject``
  - An integer or float type whose ``NumberFormat`` has a
    ``minimumIntegerDigits`` of 0, and whose values can have a zero
    integer part, is refused as unsupported, as XTCE doesn't say
    whether a digit shows (`incomplete 14`_).
* -
  - ``bare-fraction``
  - No integer digit, as ``.5``, and ``0`` for zero. Source:
    tcs-xtce's own.
