23. .. _reading-undefined-23:

    **Escapes in a string value** (`undefined 23`_). tcs-xtce reads C's
    simple escapes and ``\0``, and ``\u``, and refuses octal,
    hexadecimal and ``\U`` escapes (``\ooo``, ``\x`` and ``\U``) as
    unsupported; ``--resolve-open string-escapes:full-escapes`` reads
    them as C does.

    Why ``\u`` needs no option: the specification and the schemas leave
    open which escapes "etc." covers, and the Element Description
    settles that ``\u`` is one, saying a string's ``initialValue`` "uses
    \\u for Unicode escapes" (660.1-G-2, 4.3.2.4.2.3, p. 4-69), as
    `Where the Element Description settles a point`_ says tcs-xtce then
    does. It doesn't give the escape's form; since the schema calls the
    escapes "C language style", tcs-xtce reads ``\u`` as C reads a
    universal character name (ISO/IEC 9899:2024, 6.4.3): exactly four
    hexadecimal digits, of either case, so ``\u00e9f`` is é followed by
    f. In a string literal C refuses only a value in the surrogate range
    D800 to DFFF (its refusal of control characters and of its basic
    character set applies outside character constants and string
    literals), and so does tcs-xtce, as it does fewer than four digits.
    A character above FFFF can't be written with ``\u``, then, but can
    be written itself, or with ``\U`` under ``full-escapes``; a pair of
    UTF-16 surrogates written as two ``\u`` escapes, as Java and JSON
    write one, is refused. A character the string's character set
    doesn't have is refused too, as it is when written itself; C leaves
    such a character to the implementation (6.4.5). Earlier versions
    refused ``\u`` unless ``full-escapes`` was given.
