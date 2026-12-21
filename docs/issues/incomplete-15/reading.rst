15. .. _reading-incomplete-15:

    **The prefix and suffix of a two's complement value** (`incomplete
    15`_). Under ``--resolve-open number-format-negative:twos-complement``
    tcs-xtce refuses by default as unsupported a type whose values can be
    negative where its ``NumberFormat`` has any prefix or suffix, the
    default ``negativePrefix`` of ``-`` included (``--resolve-open
    number-format-twos-affixes:reject``); the runtimes refuse with
    ``Unformattable`` a value of such a format, negative or positive,
    that would take a prefix or suffix. A type none of whose values can
    be negative shows no two's complement, and its positive values take
    the positive prefix and suffix under every reading; its generated
    format's ``negative`` is ``reject``. Under ``digits-only`` a
    negative value shows the digits of its two's complement alone, so
    that -1 in an 8-bit integer is ``ff`` in hexadecimal, and a positive
    value still takes the positive prefix and suffix, so that 5 with a
    ``positivePrefix`` of ``+`` is ``+5``. The reading is
    tcs-xtce's own, applied alike in the generated Rust, C and Python
    and in the run-time codec.
