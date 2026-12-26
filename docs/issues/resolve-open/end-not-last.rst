* - ``end-not-last``
  - ``reject``
  - In a packet whose size varies, an entry located from its end must
    be its last (`undefined 28`_).
* -
  - ``fit``
  - Entries after it in the same entry list may follow it: the packet
    ends the location's distance after it, and they must fit in that
    distance, or decoding and encoding fail with ``BadSize``; bits
    they leave are zeros. Entries of a container derived from that
    one still may not follow it. Under an ``IncludeCondition`` it
    must still be last.
