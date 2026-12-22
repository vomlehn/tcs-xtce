* - ``valid-range-domain``
  - ``reject``
  - A type with a calibrator and a ``ValidRange`` (an argument type's
    ``ValidRangeSet``) is rejected, as the documents apply the range to
    the calibrated value and to the raw value (`contradictory 35`_).
* -
  - ``calibrated``
  - The range applies to the calibrated value; a calibrated type
    whose range has ``validRangeAppliesToCalibrated="false"`` is
    refused, as the range would never be checked. Source: the schema.
    It was the default before 1.0; ``tcsxtce-0`` takes it, but leaves
    such a range unchecked, as tcs-xtce 0 did.
* -
  - ``raw``
  - The range applies to the raw value, whatever
    ``validRangeAppliesToCalibrated`` says; encoding checks the raw
    value as its encoding rounds it. Source: the Green Book, 4.3.2.4.4.2
    (p. 4-86) and 4.3.2.4.6.2 (p. 4-94).
