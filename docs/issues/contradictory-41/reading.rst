41. .. _reading-contradictory-41:

    **Escapes in a string** ``initialValue`` (`contradictory 41`_).
    tcs-xtce reads C's simple escapes and ``\0``, and refuses octal,
    hexadecimal and universal-character escapes (``\ooo``, ``\x``, ``\u``
    and ``\U``), so the Element Description's ``\u`` is refused, unless
    ``--resolve-open string-escapes:full-escapes`` is given (see `undefined 23`_
    and Initial values under `Supported XTCE`_).
