23. .. _reading-undefined-23:

    **Escapes in a string value** (`undefined 23`_). tcs-xtce reads C's
    simple escapes and ``\0``, and refuses octal, hexadecimal and
    universal-character escapes (``\ooo``, ``\x``, ``\u`` and ``\U``);
    ``--resolve-open string-escapes:full-escapes`` reads them as C does.
