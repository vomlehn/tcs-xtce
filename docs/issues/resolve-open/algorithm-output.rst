* - ``algorithm-output``
  - ``reject``
  - An algorithm whose output parameter isn't of a float type is refused
    as unsupported (`undefined 48`_).
* -
  - ``double``
  - Every output is the double the algorithm computes. It was the
    default before 1.0; ``tcsxtce-0`` takes it.
* -
  - ``typed``
  - An output takes its parameter's type: an integer or enumeration the
    double rounded as ``calibrated-rounding`` says, a run-time error outside
    the type's range or labels, a boolean true unless 0; other types are
    refused.
