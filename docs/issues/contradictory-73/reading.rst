73. .. _reading-contradictory-73:

    **A fixed string with neither a terminator nor a size tag**
    (`contradictory 73`_). By default tcs-xtce refuses such a string as
    unsupported (``--resolve-open string-fixed-padding:reject``). Under
    ``string-fixed-padding:keep-padding`` it follows the Element
    Description: the string is its whole field, zero bytes too, and
    encoding fails with ``OutOfRange`` for a string that doesn't fill the
    field. Under ``string-fixed-padding:strip-nul`` it ends at its first
    NUL character, a zero code unit of its character set, as the schema's
    default ``TerminationChar`` would make it, or at the field's end, and
    a shorter string is written followed by a NUL character and zeros to
    the field's end; what a NUL character is in UTF-16 and UTF-32 is
    `reading-ambiguous-108`_. Each reading acts the same in
    both directions: tcs-xtce 0 decoded the whole field, as
    ``keep-padding`` does, but wrote a shorter string followed by zeros,
    as ``strip-nul`` does; ``string-fixed-padding:tcsxtce-0`` and
    ``all:tcsxtce-0`` give ``keep-padding``. The issue was named
    ``fixed-string``, its readings ``field`` and ``zero-terminated``,
    before tcs-xtce 1.0.
