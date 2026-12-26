* - ``algorithm-output-value``
  - ``reject``
  - An algorithm whose output parameter's raw and engineering values
    differ, as a calibrated integer's or float's do, and an
    enumeration's under ``algorithm-output:typed``, is refused as
    unsupported (`undefined 100`_).
* -
  - ``engineering``
  - The double an algorithm computes is the output's engineering value;
    an enumerated output under ``typed`` is refused, as no number is a
    label. It was the default before 1.0; ``tcsxtce-0`` takes it.
* -
  - ``raw``
  - The double is the output's raw value, which its type's calibrator
    makes the engineering value, a run-time error where it gives none.
    Source: tcs-xtce's own, as decoding calibrates a raw value.
