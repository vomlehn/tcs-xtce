* - ``derived-check-span``
  - ``reject``
  - The ``ErrorDetectCorrect`` of a derived container without transform
    algorithms of its own, which inherits at least one entry from its
    base containers, is refused as unsupported: XTCE doesn't say which
    bytes it covers (`undefined 159`_).
* -
  - ``whole-packet``
  - The check covers the whole packet or command from its start, or,
    for an included container, the whole container from its start,
    inherited entries too. Source: tcs-xtce's own. It was the default
    before 1.0; ``tcsxtce-0`` takes it.
