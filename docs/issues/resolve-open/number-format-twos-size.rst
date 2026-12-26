* - ``number-format-twos-size``
  - ``reject``
  - Under ``number-format-negative:twos-complement``, a calibrated,
    float or text type whose values can be negative is refused as
    unsupported, as nothing gives the size of its two's complement
    (`incomplete 16`_).
* -
  - ``type-size``
  - The type's own ``sizeInBits``; a type that doesn't write one is
    refused. Source: tcs-xtce's own.
