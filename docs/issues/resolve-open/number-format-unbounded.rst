* - ``number-format-unbounded``
  - ``reject``
  - An integer or float type whose ``NumberFormat`` has no
    ``maximumFractionDigits``, and whose values can have a fraction,
    is refused as unsupported, as XTCE doesn't say which digits
    "fully characterize the value" (`ambiguous 103`_).
* -
  - ``shortest``
  - The fewest digits that read back as the same float, a single
    precision value's own. Source: tcs-xtce's own.
