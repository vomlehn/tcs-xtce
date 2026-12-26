* - ``number-format-twos-affixes``
  - ``reject``
  - Under ``number-format-negative:twos-complement``, an integer or
    float type whose values can be negative is refused as
    unsupported where its ``NumberFormat`` has a prefix or suffix, as
    XTCE doesn't say which a two's complement, or a positive value
    beside one, shows (`incomplete 15`_).
* -
  - ``digits-only``
  - The two's complement's digits alone, and a positive value's
    prefix and suffix. Source: tcs-xtce's own.
