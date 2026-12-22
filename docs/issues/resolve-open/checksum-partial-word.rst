* - ``checksum-partial-word``
  - ``reject``
  - A named checksum whose bits aren't whole octets is refused: as
    unsupported where that is known when compiling, and otherwise
    with ``BadSize`` when decoding or encoding (`undefined 142`_). The
    only resolution.
