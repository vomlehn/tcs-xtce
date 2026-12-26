* - ``hook-input-order``
  - ``reject``
  - An input of a checksum's or transform's algorithm that the packet
    decodes after the algorithm runs, a parameter's value as an
    input of a stream's ``InvertAlgorithm`` or ``DecodingAlgorithm``,
    or a ``MathOperationCalibrator``'s operand naming a value decoded
    after the one calibrated, is refused as unsupported (`undefined 85`_). It is the only
    resolution, as no reading is reasonable (see
    `reading-undefined-85`_).
