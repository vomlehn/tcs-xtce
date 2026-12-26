59. .. _reading-undefined-59:

    **What it is to interpret an element** (`undefined 59`_). tcs-xtce
    interprets an element by reading it, checking it and either using it
    to lay out, encode and decode packets or reporting it as data. An
    element that tells a ground system what to do, such as a verifier, a
    transmission constraint or an interlock, is reported as data, and
    acting on it is the commanding system's work.

    Why no option: nothing tcs-xtce encodes, decodes or refuses depends on what
    interpreting means, as it acts on no element that tells a ground system what
    to do; an option would select nothing it does.
