* - ``fixed-value-short``
  - ``reject``
  - A ``FixedValueEntry`` whose ``binaryValue`` has fewer bits than its
    ``sizeInBits`` is refused as unsupported, as Yamcs refuses it (`ambiguous
    3`_).
* -
  - ``zero-extend``
  - A ``FixedValueEntry`` whose ``binaryValue`` has fewer bits than its
    ``sizeInBits`` gets leading zeros (`ambiguous 3`_). It was the default
    before 1.0; ``tcsxtce-0`` takes it.
