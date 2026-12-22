* - ``number-text``
  - ``reject``
  - An integer or float type with a ``StringDataEncoding`` is refused
    as unsupported, as XTCE doesn't say what form its text takes
    (`undefined 19`_).
* -
  - ``decimal-text``
  - Its text is in the lexical form of XML Schema 1.0's ``xs:integer``
    or ``xs:double``, read exactly, and written in their canonical form
    (see `reading-undefined-19`_); text of any other form fails decoding
    with ``InvalidValue``.
