30. .. _reading-undefined-30:

    **Transforms on data that isn't whole bytes** (`undefined 30`_).
    tcs-xtce rejects a transform in a container whose ``SizeInBits`` isn't
    whole bytes, and in an included or repeated container without one
    (``--resolve-open transform-size:reject``), and on data that may not
    start on a byte boundary (``transform-start:reject``); each is the
    only resolution. A reading of either would cost too much: transform
    algorithms take and give bytes, so one would have to say where in the
    bytes the other bits go and how many bytes an unsized container takes
    on the wire, and give the application's transform functions, in
    every language, a way to take and give bits. tcs-xtce also refuses as
    unsupported transformed binary data that isn't whole bytes
    (``--resolve-open transform-bits:reject``, its only resolution), for
    the same reason, and transformed binary data whose ``bitOrder`` is
    ``leastSignificantBitFirst`` (``--resolve-open
    transform-bit-order:reject``, its only resolution), as nothing says
    whether the algorithm takes each byte as sent or with its bits
    reversed. A reading of the second would cost too much: every
    language's runtime would have to reverse the bits of each byte given
    to and taken from the application's transform functions.
