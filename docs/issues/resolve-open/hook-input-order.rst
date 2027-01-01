* - ``hook-input-order``
  - ``reject``
  - An input of a checksum's or transform's algorithm that the packet
    decodes after the algorithm runs, a parameter's value as an
    input of a stream's ``InvertAlgorithm`` or ``DecodingAlgorithm``,
    or a ``MathOperationCalibrator``'s operand naming a value decoded
    after the one calibrated, is refused as unsupported (`undefined
    85`_). Only the operand has a reasonable reading (see
    `reading-undefined-85`_).
* -
  - ``previous-value``
  - Not built yet: a ``MathOperationCalibrator``'s operand naming a
    value decoded after the one calibrated would be that value's last
    one, which a packet before gave it, read from the current value
    table; the algorithms' inputs would still be refused. Giving it is
    an error that says so. Source: the XTCE 1.3 schema's
    ``ParameterInstanceRefOperand``, "the last received/assigned value"
    (line 2876).
