* - ``number-format-rounding``
  - ``reject``
  - An integer or float type whose values can have more fraction
    digits than its ``NumberFormat``'s ``maximumFractionDigits`` is
    refused as unsupported, as XTCE doesn't say how the rest are
    dropped (`incomplete 11`_).
* -
  - ``half-even``
  - Rounded to the nearest, a tie to an even last digit. Source:
    Java's ``DecimalFormat``, whose default it is.
* -
  - ``half-up``
  - Rounded to the nearest, a tie towards positive infinity, as
    ``calibrated-rounding:half-up`` rounds. Source: tcs-xtce's own.
* -
  - ``truncate``
  - The digits beyond are dropped, rounding towards zero. Source:
    tcs-xtce's own.
