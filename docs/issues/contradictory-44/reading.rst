44. .. _reading-contradictory-44:

    **An** ``IncludeCondition`` **the 5.5 example doesn't have**
    (`contradictory 44`_). No reading needed: tcs-xtce reads the entry as
    it is written, with no ``IncludeCondition``, and refuses a container
    that includes an abstract container others derive from unless
    ``--resolve-open dynamic-match:first`` or ``dynamic-match:overlay``
    reads it (`contradictory 22`_).
