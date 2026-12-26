* - ``alarm-context-count``
  - ``reject``
  - An alarm with more than one definition (``ContextAlarm`` or
    ``DefaultAlarm``), one of them with ``minViolations`` or
    ``minConformance`` above 1, is refused as unsupported, as whether
    a run of samples crosses a change of context is read both ways
    (`contradictory 83`_).
* -
  - ``one-count``
  - One count of samples in a row per parameter, shared by every
    definition. Source: the Green Book, 4.3.2.3.3.1 (p. 4-49). It was
    the default before 1.0; ``tcsxtce-0`` takes it.
