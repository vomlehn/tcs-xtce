* - ``string-escapes``
  - ``reject``
  - A string ``initialValue`` may have C's simple escapes, ``\0`` and
    ``\u`` (read whatever the reading, see `undefined 23`_); octal,
    hexadecimal and ``\U`` escapes are refused as unsupported
    (`undefined 23`_, `contradictory 41`_).
* -
  - ``full-escapes``
  - It may have all of C's escapes, read as C reads them: ``\ooo`` (one
    to three octal digits) and ``\x`` (every hexadecimal digit that
    follows) each give one code unit of the string's character set, so
    ``\xC3\xA9`` is é in UTF-8 and Ã© in ISO-8859-1, and code units in a
    row must be text in that set; ``\U`` with eight hexadecimal digits,
    like ``\u``, gives a character.
