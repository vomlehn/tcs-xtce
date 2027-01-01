40. .. _reading-undefined-40:

    **The regular expressions of string alarms** (`undefined 40`_).
    tcs-xtce: Python's syntax, without backreferences, lookarounds and
    other assertions, POSIX and Unicode classes, a class inside a class,
    class operations, and flags other than ``(?i)`` at the start, which
    are rejected, naming what was found (``--resolve-open
    alarm-pattern:reject``, its only resolution).

    A pattern may match a part of the string, as Python's ``re.search``
    finds one: it may start anywhere unless it begins with ``^``, and end
    anywhere unless it ends with ``$``, which also matches before a
    newline that ends the string, as a ``restrictionPattern`` is read
    (`reading-undefined-18`_).

    Why no option for the match: the specification and the schemas don't
    say whether a pattern must match the whole string or may match a part
    of it, and the Element Description settles it (`Where the Element
    Description settles a point`_). Its example restricts a string type to
    "strings that start with 'REDALERT'" and gives it a critical alarm
    with ``matchPattern="SHIELDS DOWN TO"``, "the critical alarm
    regarding 'SHIELDS DOWN TO'", adding that any other REDALERT string is
    only a warning (660.1-G-2, 4.3.2.4.2.9.4, p. 4-74); that alarm can be
    raised only if a pattern may match a part of the string. Earlier
    versions had a ``--resolve-open`` option for the point,
    ``alarm-match``, which refused such a pattern by default; its reading
    ``search`` is what tcs-xtce now always does, and its reading
    ``whole``, tcs-xtce 0's, is gone. That ``$`` also matches before a
    final newline is ``re.search``'s choice, which nothing in XTCE
    settles.
