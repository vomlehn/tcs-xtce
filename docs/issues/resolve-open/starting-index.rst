* - ``starting-index``
  - ``reject``
  - An array type with a dimension whose ``StartingIndex`` isn't a
    ``FixedValue`` of 0 is refused as unsupported (`ambiguous 7`_).
* -
  - ``offset``
  - The dimension holds ``EndingIndex`` - ``StartingIndex`` + 1
    elements, indexed from ``StartingIndex``. It was the default before
    1.0; ``tcsxtce-0`` takes it. Source: tcs-xtce's own, after the
    schema's word ``StartingIndex``.
