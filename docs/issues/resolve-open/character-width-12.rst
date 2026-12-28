* - ``character-width-12``
  - ``reject``
  - An XTCE 1.2 string type with a ``characterWidth`` is refused as
    unsupported where its encoding can code a character whose code point
    needs more bits than the width, or where it has no
    ``StringDataEncoding`` of its own, as XTCE 1.2 doesn't say whether
    the width limits the characters a value holds (`undefined 180`_).
* -
  - ``hint``
  - The width is a hint about the size of the engineering value, limiting
    no character, as XTCE 1.3 says.
* -
  - ``limit``
  - Not built yet: only the characters whose code points fit in the
    width would be allowed, a value holding another refused, and a
    character beyond U+FFFF would never fit a width of 16. Giving it is
    an error that says so. Source: the Element Description, 4.3.2.4.2.5.
