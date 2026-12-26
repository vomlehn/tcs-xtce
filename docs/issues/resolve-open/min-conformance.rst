* - ``min-conformance``
  - ``reject``
  - An alarm without a ``minConformance`` whose ``minViolations`` is more
    than 1 is rejected.
* -
  - ``one``
  - An alarm without a ``minConformance`` leaves its alarm state after 1
    sample out of alarm, the XTCE 1.3 schema's default (`contradictory 26`_).
    It was the default before 1.0; ``tcsxtce-0`` takes it.
* -
  - ``min-violations``
  - It leaves it after as many as its ``minViolations``, as the
    schema's annotation says, and as XTCE 1.2, which has no default,
    has it.
