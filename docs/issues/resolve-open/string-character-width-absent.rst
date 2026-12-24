* - ``string-character-width-absent``
  - ``reject``
  - Asking a string type's ``characterWidth`` where the type, and every
    type it inherits from, leaves it out is refused: the run-time
    codec's ``Mission::character_width`` returns
    ``CharacterWidthError::Absent`` (``XTCE_DYN_ERROR_NO_CHARACTER_WIDTH``
    in C, ``ValueError`` in Python), naming this option. Only the query
    is refused; the document is read, and its strings decoded and
    encoded, as under every reading. The XTCE 1.2 and 1.3 schemas give
    the attribute no default, and say only that it is an optional hint
    about the size of the data type to use internally.
* -
  - ``absent``
  - The query reports no width: ``Ok(None)`` in Rust,
    ``XTCE_DYN_CHARACTER_WIDTH_ABSENT`` in C and C++, ``None`` in
    Python, each told apart from a width given. Source: tcs-xtce's own,
    as the attribute is left out.
* -
  - ``unicode``
  - The query reports a width that holds every Unicode character:
    ``CharacterWidth::Unicode`` in Rust,
    ``XTCE_DYN_CHARACTER_WIDTH_UNICODE`` in C and C++, ``"unicode"`` in
    Python. Source: the Green Book, 4.3.2.4.2.5, which takes a string
    type without the attribute to hold all of Unicode; the schemas'
    annotation agrees, saying a tolerant implementation makes its
    engineering data types big enough for every character.
