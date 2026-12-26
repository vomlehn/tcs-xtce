* - ``alarm-pattern``
  - ``reject``
  - A string alarm's ``matchPattern`` that uses what the syntax read
    for it doesn't have -- backreferences, lookarounds and other
    assertions, POSIX and Unicode classes, a class inside a class,
    class operations, and flags other than ``(?i)`` at the start -- is
    refused as unsupported, naming what was found, as XTCE doesn't say
    which regular expressions these are (`undefined 40`_). It is the
    only resolution for now.
