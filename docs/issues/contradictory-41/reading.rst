41. .. _reading-contradictory-41:

    **Escapes in a string** ``initialValue`` (`contradictory 41`_).
    tcs-xtce reads the Element Description's ``\u`` with C's simple
    escapes and ``\0``, the ``\u`` as C reads a universal character name
    (ISO/IEC 9899:2024, 6.4.3): exactly four hexadecimal digits naming a
    character other than a surrogate. It refuses octal, hexadecimal and
    ``\U`` escapes (``\ooo``, ``\x`` and ``\U``) as unsupported, unless
    ``--resolve-open string-escapes:full-escapes`` is given (see
    `reading-undefined-23`_, which says why ``\u`` needs no option, and
    Initial values under `Supported XTCE`_). Earlier versions refused
    the Element Description's ``\u`` unless ``full-escapes`` was given.
