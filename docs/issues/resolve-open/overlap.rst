* - ``overlap``
  - ``reject``
  - A packet in which a location may place an entry back over bits already
    placed is rejected, worked out from positions that don't depend on the
    data, and assumed where they do.
* -
  - ``overwrite``
  - An entry placed back over bits already placed overwrites them when
    encoding, and reads them again when decoding (`undefined 8`_). It was the
    default before 1.0; ``tcsxtce-0`` takes it.
* -
  - ``runtime-error``
  - Placing an entry before the end of the one before it fails with
    ``BadPosition``.
