* - ``partial-bit-order-binary``
  - ``reject``
  - Binary data of more than a byte that isn't whole bytes, with ``bitOrder``
    ``leastSignificantBitFirst``, is refused as unsupported (`undefined 3`_).
    It is the only resolution, as no reasonable reading exists (see
    `reading-undefined-3`_).
