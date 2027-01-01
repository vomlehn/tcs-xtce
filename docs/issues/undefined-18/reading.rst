18. .. _reading-undefined-18:

    **The regular expressions of string types** (`undefined 18`_). A
    ``restrictionPattern`` is read in the syntax of string alarms (see
    `reading-undefined-40`_), and a match anywhere in the string is
    enough, as Python's ``re.search`` finds one: ``^`` anchors it at the
    start, and ``$`` at the end or before a newline that ends the
    string. Decoding and encoding refuse a value that doesn't match with
    ``OutOfRange``, and an ``initialValue`` that doesn't is refused. A
    pattern that uses what that syntax doesn't have is refused as
    unsupported (``--resolve-open restriction-pattern:reject``, the only
    resolution for now), as XTCE gives the syntax nowhere.

    Why no option for the match: the Element Description settles it. Its
    examples say that ``restrictionPattern="^PSU-B:"`` allows "Only
    strings that start with 'PSU-B:'" (660.1-G-2, 4.3.2.2.3.3.2, p. 4-20)
    and that ``"^REDALERT"`` restricts a type to strings that start with
    it (4.3.2.4.2.9.4, p. 4-74), which a pattern matching the whole
    string would make false. Earlier versions offered ``whole`` and
    ``search`` as readings of ``restriction-pattern``; ``search`` is what
    tcs-xtce now always does, and ``whole`` is gone. That ``$`` also
    matches before a final newline is ``re.search``'s choice, which
    nothing in XTCE settles.
