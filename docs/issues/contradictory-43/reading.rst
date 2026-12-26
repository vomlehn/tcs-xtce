43. .. _reading-contradictory-43:

    **The stream example's sync pattern** (`contradictory 43`_). By
    default tcs-xtce refuses as unsupported a ``SyncPattern`` whose
    ``pattern`` holds more than its ``patternLengthInBits``
    (``--resolve-open sync-pattern-length:reject``): one with a one bit
    at or above that length, or written in more octets than the length
    needs. ``xs:hexBinary`` writes whole octets, so zeros on the left
    that only fill out the last octet, such as those of ``1D`` with a
    length of 5, are not more. Under
    ``sync-pattern-length:truncate-left``, tcs-xtce 0's reading, the
    pattern is truncated from the left to its length, as the schema says
    (XTCE 1.3 schema, ``SyncPatternType``'s ``patternLengthInBits``,
    line 3107), so the example's pattern is ``1D``, surely not what was
    meant (see Streams under `Supported XTCE`_);
    ``sync-pattern-length:tcsxtce-0`` and ``all:tcsxtce-0`` give it too.

    A reading that takes the whole pattern, as the example surely means,
    is not offered, as it would contradict the schema's explicit rule; a
    document that means the whole marker gives ``patternLengthInBits``
    its whole length.
