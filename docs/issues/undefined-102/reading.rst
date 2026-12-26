102. .. _reading-undefined-102:

     **A terminated string with no terminator within its size**
     (`undefined 102`_). A ``Variable`` string whose size a
     ``DynamicValue`` or ``DiscreteLookupList`` gives, ended by a
     ``TerminationChar``, is read under ``--resolve-open
     string-sizes:tag-or-terminator`` and, as the terminator counts in that
     size, ``string-size-includes:counted-in``. Under ``--resolve-open
     missing-terminator:runtime-error``, the default, the terminator must
     lie within that size: decoding fails with ``Unterminated``
     (``XTCE_PK_UNTERMINATED``, 22, in C), naming the field, where the
     bytes the size gives hold none, and encoding fails with ``TooLong``
     for a value that leaves no room for it. Under
     ``missing-terminator:fill-allocation`` the string runs to the end of
     those bytes, and a value that fills them is written without a
     terminator, as tcs-xtce 0 read it; ``missing-terminator:tcsxtce-0``
     and ``all:tcsxtce-0`` give it too. With a size of 3 bytes, the bytes
     ``41 42 43`` are refused under one and ``ABC`` under the other; ``41 42
     00`` is ``AB`` under both. Both readings are tcs-xtce's own, applied
     alike in the generated Rust, C and Python and in the run-time codec.

     A string bounded by its ``maxSizeInBits`` alone is read until its
     terminator, and decoding fails with ``TooLong`` where it passes that
     bound first, under either reading. A ``Fixed`` size with a
     ``TerminationChar`` is not this issue: the string may fill it, as the
     Element Description says it "may be shorter" than its size
     (660.1-G-2, 4.3.2.2.5.5.5, p. 4-29). Under
     ``string-size-includes:counted-apart`` the terminator always follows
     the size the string is given, and decoding fails with
     ``Unterminated`` where it isn't there, under either reading.

     Refusing the document isn't offered, so ``missing-terminator`` has no
     ``reject``, an exception the user approved to the rule that the most
     restrictive reading is the default: only a packet or a value without
     the terminator relies on the point, which the default refuses when it
     comes.
