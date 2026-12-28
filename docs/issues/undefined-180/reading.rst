180. .. _reading-undefined-180:

     **Whether an XTCE 1.2 string type's characterWidth limits its
     characters** (`undefined 180`_). By default tcs-xtce refuses as
     unsupported an XTCE 1.2 string type with a ``characterWidth`` whose
     encoding can code a character beyond it, or that has no
     ``StringDataEncoding`` of its own (``--resolve-open
     character-width-12:reject``; see `Reading XTCE 1.2`_).
     ``character-width-12:hint`` takes the width as a hint, limiting no
     character, as XTCE 1.3 does. ``character-width-12:limit``, which
     would allow only the characters whose code points fit in the width,
     a character beyond U+FFFF never fitting a width of 16, isn't built
     yet: XTCE 1.3, into which tcs-xtce converts the document, can't say
     it, and the run-time codec and the generated code would have to
     refuse such a value. A type whose encoding codes no character
     beyond its width reads alike under every reading.
