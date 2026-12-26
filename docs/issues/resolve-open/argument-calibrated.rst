* - ``argument-calibrated``
  - ``reject``
  - A comparison on an argument whose raw value isn't its value -- one with a
    calibrator, an enumeration, a boolean held as text, a time -- is
    rejected.
* -
  - ``as-telemetry``
  - A comparison reads an argument's raw value with
    ``useCalibratedValue="false"`` and its calibrated value otherwise, as for
    a parameter, as the schema says (`contradictory 38`_). It was the default
    before 1.0; ``tcsxtce-0`` takes it.
* -
  - ``reversed-for-commands``
  - A comparison reads an argument's calibrated value with
    ``useCalibratedValue="false"`` and its raw value otherwise, as the
    Element Description (3.4.3.2.6) says of command parameters.
    Parameters, and an algorithm's inputs, are read as before. A
    comparison on an enumeration argument whose value is a label, such
    as ``ON``, is refused when read, as the raw value is an integer.
