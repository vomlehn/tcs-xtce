* - ``number-format-zero``
  - ``reject``
  - An integer or float type whose values can be zero is refused as
    unsupported where its ``NumberFormat`` has a positive prefix or
    suffix, as XTCE leaves zero's to the implementation (`undefined
    126`_).
* -
  - ``by-sign``
  - Zero takes the positive prefix and suffix, and negative zero the
    negative ones, as ``-0``. Source: tcs-xtce's own.
