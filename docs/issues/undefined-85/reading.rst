85. .. _reading-undefined-85:

    **An algorithm's input decoded after the algorithm runs**
    (`undefined 85`_). tcs-xtce refuses an input of a ``Checksum``'s
    ``InputAlgorithm`` or of a transform algorithm that the packet
    decodes after the algorithm runs, and a parameter's value as an
    input of an ``AutoInvert``'s ``InvertAlgorithm`` or a
    ``CustomStream``'s ``DecodingAlgorithm``, which run before the
    packets the stream carries are decoded, and a
    ``MathOperationCalibrator``'s ``ParameterInstanceRefOperand`` naming
    a value the packet decodes after the one calibrated (``--resolve-open
    hook-input-order:reject``, its only resolution). No reading is
    reasonable, as such an input has no value yet when the algorithm
    runs. Give an input decoded before the algorithm runs, or a
    ``Constant``.
