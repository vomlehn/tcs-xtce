108. .. _reading-ambiguous-108:

     **What a NUL is in UTF-16 and UTF-32** (`ambiguous 108`_). Where
     ``string-fixed-padding:strip-nul`` ends a fixed-size string at its
     first NUL, the NUL is the character U+0000, a zero code unit: one
     zero byte in US-ASCII, the single-byte sets and UTF-8, two in UTF-16
     and four in UTF-32, found only where a code unit starts, both when
     decoding and when writing a NUL after a shorter string. A zero byte
     that is part of a code unit ends nothing: the UTF-16BE field
     ``00 41 20 ac 00 00`` holds ``A€``, and the UTF-32BE field
     ``00 00 03 a9 00 00 00 00`` holds ``Ω``. It is what tcs-xtce 0's
     ``fixed-string:zero`` did.

     Why no option: the schema's annotation on each ``TerminationChar``
     (XTCE 1.3 schema, lines 4240, 4281 and 4323; XTCE 1.2 schema, at the
     elements on lines 3985, 4019 and 4053) calls its default, ``00``,
     "null", a character rather than a byte, and the same schema offers
     UTF-16 and UTF-32 (lines 4395 to 4420); read as a zero byte found
     anywhere, that default would end almost every UTF-16 string before
     its first character, so it would be unusable for six of the listed
     encodings. The Element Description's own example terminator is the
     two bytes ``0000`` (660.1-G-2, 4.3.2.2.5.5.5, p. 4-29). Whether that
     default applies at all to a string with no ``TerminationChar``
     stays open, as `reading-contradictory-73`_
     (``--resolve-open string-fixed-padding``). Earlier versions had an
     option, ``--resolve-open nul-width``, whose default refused such a
     string; it is gone, and giving it is an error.
