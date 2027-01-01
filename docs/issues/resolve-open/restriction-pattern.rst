* - ``restriction-pattern``
  - ``reject``
  - A string type's ``restrictionPattern`` that uses what the syntax
    read for it doesn't have -- the syntax of a string alarm's
    ``matchPattern`` (see `reading-undefined-40`_) -- is refused as
    unsupported, naming what was found, so that ``--skip-unsupported``
    skips the packets that use it, as XTCE doesn't say which regular
    expressions these are (`undefined 18`_). It is the only resolution
    for now. A pattern in that syntax is read with no option: a match
    anywhere in the string is enough.
