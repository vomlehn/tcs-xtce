* - ``restriction-pattern``
  - ``reject``
  - A string type's ``restrictionPattern`` is refused as unsupported,
    so that ``--skip-unsupported`` skips the packets that use it, as
    XTCE gives it no syntax and doesn't say whether it matches the
    whole string (`undefined 18`_).
* -
  - ``whole``
  - It is a regular expression of the syntax string alarms' are read
    with (see `reading-undefined-40`_), and must match the whole
    string: decoding and encoding refuse a value that doesn't with
    ``OutOfRange``, and an ``initialValue`` that doesn't is refused.
* -
  - ``search``
  - The same, but a match anywhere in the string is enough, as with
    Python's ``re.search``: ``^`` anchors it at the start, and ``$`` at
    the end or before a newline that ends the string.
