32. .. _reading-incomplete-32:

    **A string type's width without characterWidth**
    (`incomplete 32`_). tcs-xtce follows the Element Description
    (4.3.2.4.2.5, p. 4-69): a string type that, with every type it
    inherits from, leaves ``characterWidth`` out holds every character
    of Unicode. ``Mission::character_width`` reports it as
    ``CharacterWidth::Unicode``, the C bridge's
    ``xtce_dyn_character_width`` as ``XTCE_DYN_CHARACTER_WIDTH_UNICODE``,
    the C++ wrapper the same, and Python's ``Mission.character_width``
    as ``"unicode"``. The width decodes and encodes nothing: the encoding
    gives each string's size in the packet.

    Why no option: the specification and the schemas leave the point
    open, and the Element Description settles it, as `Where the Element
    Description settles a point`_ says.
