* - ``number-format-overflow``
  - ``reject``
  - An integer or float type whose values can have more integer
    digits than its ``NumberFormat``'s ``maximumIntegerDigits`` is
    refused as unsupported, as XTCE doesn't say what is shown then
    (`incomplete 13`_).
* -
  - ``value-error``
  - The document is read, and such a value is refused with
    ``Unformattable`` where it is shown. Source: tcs-xtce's own.
* -
  - ``all-digits``
  - Every integer digit is shown. Source: tcs-xtce's own.
