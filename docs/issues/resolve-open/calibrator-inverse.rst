* - ``calibrator-inverse``
  - ``reject``
  - Packing a telemetry value from its engineering value fails with
    ``NotInvertible`` at run time where a calibrator the document gives
    its type would be inverted to find the raw value. A document is
    refused where ``constant-changed:runtime-error`` would need the
    calibrator inverted to compare a constant's float or integer
    ``initialValue``
    with a packet's value (`undefined 176`_). XTCE doesn't say whether
    encoding inverts a telemetry type's calibrator (`undefined 158`_).
* -
  - ``invert``
  - The calibrator is inverted, as tcs-xtce did before the option, in
    packing and in finding the value a packet holds for a constant's
    calibrated ``initialValue``. It was the default before 1.0;
    ``tcsxtce-0`` takes it.
