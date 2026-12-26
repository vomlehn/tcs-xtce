88. .. _reading-undefined-88:

    **A checksum field as an algorithm's input** (`undefined 88`_). A
    checksum field's value is computed only once the packet is written,
    after any transform algorithm or checksum that takes it as an input
    has run, and XTCE doesn't say whether such an input is the checksum
    received or the one about to be computed. By default tcs-xtce
    refuses a ``Checksum``'s ``InputAlgorithm``, or a
    ``FromBinaryTransformAlgorithm`` or ``ToBinaryTransformAlgorithm``,
    given a checksum field of the packet as an input, as unsupported
    (``--resolve-open checksum-input:reject``); ``checksum-input:tcsxtce-0``
    and ``all:tcsxtce-0`` give that too, as tcs-xtce 0 refused it. Under
    ``checksum-input:received``, decoding gives the algorithm the value
    received, and encoding the packet fails with ``Missing``, naming the
    field, in the generated code of every language and in the run-time
    codec, as there is no value to give it before the packet is written.
    It is tcs-xtce's own reading.
