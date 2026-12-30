* - ``end-not-last``
  - ``reject``
  - In a packet whose size varies, an entry located from its end must
    be its last (`undefined 28`_).
* -
  - ``fit``
  - Entries after it in the same entry list may follow it: the packet
    ends the location's distance after it, and they must fit in that
    distance, or decoding and encoding fail with ``BadSize``. Decoding
    places the entry that distance back from the end of the data, then
    reads the entries after it; encoding writes it after the entry
    before it, then the entries after it, then zeros to the distance,
    so that decoding finds each where encoding put it. Where a short
    packet places it over the entries before it, ``overlap`` decides
    if the distance and the entry's size are fixed; if a value gives
    either, decoding fails with ``BadPosition`` under every reading of
    ``overlap``, which doesn't cover such a place. The bits the entries after it leave, and any gap before it, are
    unused bits, which ``unused-bits`` decides. Entries of a container
    derived from that one still may not follow it. Under an
    ``IncludeCondition`` it must still be last.
