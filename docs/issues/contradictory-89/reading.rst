89. .. _reading-contradictory-89:

    **A one-character name before an index or a member**
    (`contradictory 89`_). By default tcs-xtce refuses, as it reads the
    document, a ``parameterRef`` or ``outputParameterRef`` with an index or
    a member after a name of one character, such as ``a[1]``, ``a.b``,
    ``S/a[1]`` or ``/S/a.b[2]``, as the schema's pattern does, naming it and
    saying where it is (``--resolve-open path-short-name:reject``). Under
    ``path-short-name:any-name`` the name may be any ``NameType`` name, as
    the type's annotation says, and ``a[1]`` names element 1 of the array
    parameter ``a``; tcs-xtce 0 read it so, and
    ``path-short-name:tcsxtce-0`` and ``all:tcsxtce-0`` give it too. With
    a name of two or more characters, as in ``ab[1]`` and ``ab.c``, the
    readings agree.

    Under every reading, a reference that neither the pattern nor the
    annotation allows is refused as the document is read, saying what a
    reference is: an empty one, an index that isn't a whole number in
    brackets (``a[]``, ``a[x]``, ``a[-1]``), a ``.`` with no member's name
    after it (``a.``, ``a..b``), an index or a member in the path before
    the last ``/``, a path that ends in ``/``, ``.`` or ``..`` with no
    name, and a name directly after an index of a one-character name
    (``a[1]x``). A name directly after an index of a longer name, as in
    ``ab[1]c``, which only the pattern allows, is refused too, as the
    document is read, under every reading, with no setting to relax it
    (`undefined 143`_). A reference with ``:`` is
    refused by the schema's pattern whatever this point's reading (see
    `reading-contradictory-70`_). The
    check doesn't rest on a schema validator's reading of the pattern:
    libxml2's takes ``a[1]x``.
