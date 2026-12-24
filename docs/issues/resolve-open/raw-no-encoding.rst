* - ``raw-no-encoding``
  - ``reject``
  - A comparison of the raw value of a parameter whose type has no data
    encoding is refused as unsupported (`incomplete 31`_).
* -
  - ``calibrated-as-raw``
  - The raw value is the calibrated value: with no data encoding there
    is no conversion between the two, and so the comparison compares
    the calibrated value, and its value is read as a calibrated
    comparison's is. Source: tcs-xtce's own, as no document says what
    the raw value of such a parameter is.
