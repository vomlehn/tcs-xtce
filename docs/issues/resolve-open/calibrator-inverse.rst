* - ``calibrator-inverse``
  - ``reject``
  - Packing a telemetry value from its engineering value fails with
    ``NotInvertible`` at run time where a calibrator the document gives
    its type would be inverted to find the raw value; no document is
    refused. XTCE doesn't say whether encoding inverts a telemetry
    type's calibrator (`undefined 158`_).
* -
  - ``invert``
  - The calibrator is inverted, as tcs-xtce did before the option. It
    was the default before 1.0; ``tcsxtce-0`` takes it.
