108. .. _reading-ambiguous-108:

     **What a NUL is in UTF-16 and UTF-32** (`ambiguous 108`_). By default
     tcs-xtce refuses as unsupported a fixed-size UTF-16 or UTF-32 string
     that ``string-fixed-padding:strip-nul`` would end at its first NUL
     (``--resolve-open nul-width:reject``), as XTCE gives that NUL as the
     one byte ``00``, which there may be a zero byte or the NUL character.
     In US-ASCII, the single-byte sets and UTF-8 the two are the same, and
     nothing is refused. Under ``nul-width:whole-character`` the NUL is the
     character U+0000, a zero code unit, two zero bytes in UTF-16 and four
     in UTF-32, found only where a code unit starts, both when decoding and
     when writing a NUL after a shorter string. A zero byte that is part of
     a code unit ends nothing: the UTF-16BE field ``00 41 20 ac 00 00``
     holds ``A€``, and the UTF-32BE field ``00 00 03 a9 00 00 00 00``
     holds ``Ω``. It is what tcs-xtce 0's ``fixed-string:zero`` did, and
     ``nul-width:tcsxtce-0`` and ``all:tcsxtce-0`` give it. Reading a
     single zero byte as the end isn't offered: it would end most UTF-16
     text before its first character, and no other tool surveyed reads it
     so.
