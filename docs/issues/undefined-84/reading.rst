84. .. _reading-undefined-84:

    **A stream fed from two places** (`undefined 84`_). tcs-xtce refuses
    a stream that two others feed, through a ``StreamRef``, a
    ``CustomStream``'s ``decodedStreamRef`` or its ``encodedStreamRef``,
    as unsupported (``--resolve-open stream-sources:reject``, its only
    resolution), and the streams it feeds with it; two paths to one
    stream aren't a loop. No reading is reasonable, as nothing says how
    the bytes of two sources would combine. To work around it, have the
    ``CustomStream`` decode into a stream of its own, a copy of the other
    with another name, so that each stream has one source.
