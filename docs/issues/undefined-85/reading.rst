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
    hook-input-order:reject``). For the algorithms' inputs no reading is
    reasonable, as such an input has no value yet when the algorithm
    runs. Give an input decoded before the algorithm runs, or a
    ``Constant``. For the operand the schema offers one:
    ``ParameterInstanceRefOperand`` references "the last
    received/assigned value" of the parameter (XTCE 1.3 schema, line
    2876; XTCE 1.2 line 2733), which, for a value this packet has yet to
    decode, is the one a packet before gave it.
    ``hook-input-order:previous-value``, which would read it so from the
    current value table, isn't built yet: the run-time codec's
    calibrators don't read the table, and the generated codecs keep
    none.
