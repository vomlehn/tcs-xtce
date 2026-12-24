32. .. _reading-contradictory-32:

    **What a name may hold** (`contradictory 32`_). Every reading
    follows the XTCE 1.2 and 1.3 schemas' ``NameType`` as far as it
    goes: a name with ``.``, ``[``, ``]``, ``:``, ``/``, a space, a tab
    or a line break, or an empty one, is an issue. Under ``--resolve-open
    name-characters:permissive``, tcs-xtce 0's reading, a name may hold
    any other character, as ``NameType`` says.

    By default tcs-xtce refuses as unsupported a name with a character
    the schema allows and the specification's text doesn't
    (``--resolve-open name-characters:reject``): any but the letters of
    either case, digits, ``_``, ``-`` and ``\``. The reading of tcs-xtce
    0 is ``name-characters:permissive``, which
    ``name-characters:tcsxtce-0`` and ``all:tcsxtce-0`` give too.

    The specification's own set isn't offered as a reading: read
    literally, its "numeric, a-z letters, underscores, hyphens, or
    backslashes" (XTCE 1.2 specification, p. 5) refuses an uppercase letter, and
    so almost every document.
