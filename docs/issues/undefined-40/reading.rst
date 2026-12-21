40. .. _reading-undefined-40:

    **The regular expressions of string alarms** (`undefined 40`_).
    tcs-xtce: Python's syntax, without backreferences, lookarounds and
    other assertions, POSIX and Unicode classes, a class inside a class,
    class operations, and flags other than ``(?i)`` at the start, which
    are rejected, naming what was found (``--resolve-open
    alarm-pattern:reject``, its only resolution).

    Whether a pattern must match the whole string or may match a part of
    it is read two ways. Under ``--resolve-open alarm-match:whole``,
    tcs-xtce 0's reading, tcs-xtce's own, as XML Schema's patterns are
    read, the whole string must match. Under ``alarm-match:search`` a
    part of it may, as Python's ``re.search`` finds one: the pattern may
    start anywhere unless it begins with ``^``, and end anywhere unless it
    ends with ``$``, which also matches before a newline that ends the
    string, as ``restriction-pattern:search`` reads a
    ``restrictionPattern``. The Element Description's example supports
    it (660.1-G-2, 4.3.2.4.2.9.4, p. 4-74): a string type restricted to
    "strings that start with 'REDALERT'" has a critical alarm with
    ``matchPattern="SHIELDS DOWN TO"``, which can be raised only if a
    pattern may match a part of the string.

    By default tcs-xtce refuses as unsupported a string alarm whose
    ``matchPattern`` matches some string in part and not as a whole
    (``--resolve-open alarm-match:reject``), which it finds by comparing
    the two automata: nearly every pattern does, even ``^ERR$``, which
    under ``search`` also matches ``"ERR\n"``; ``[\s\S]*`` doesn't. The
    reading of tcs-xtce 0 is ``alarm-match:whole``, which
    ``alarm-match:tcsxtce-0`` and ``all:tcsxtce-0`` give too.
