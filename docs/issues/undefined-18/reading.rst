18. .. _reading-undefined-18:

    **The regular expressions of string types** (`undefined 18`_).
    tcs-xtce rejects ``restrictionPattern`` by default (``--resolve-open
    restriction-pattern:reject``). ``restriction-pattern:whole`` reads it
    in the syntax of string alarms (see `reading-undefined-40`_), matching
    the whole string, and ``restriction-pattern:search`` the same,
    matching anywhere in it; under either, decoding and encoding refuse a
    value that doesn't match with ``OutOfRange``, and an ``initialValue``
    that doesn't is refused.
