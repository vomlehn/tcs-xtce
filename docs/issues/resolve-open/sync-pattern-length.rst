* - ``sync-pattern-length``
  - ``reject``
  - A ``SyncPattern`` whose ``pattern`` holds more than its
    ``patternLengthInBits`` is refused as unsupported (`contradictory
    43`_): one with a one bit at or above that length, or written in
    more octets than the length needs, ``xs:hexBinary`` writing whole
    octets.
* -
  - ``truncate-left``
  - The pattern is truncated from the left to its length. It was the
    default before 1.0; ``tcsxtce-0`` takes it. Source: the schema,
    ``SyncPatternType``'s ``patternLengthInBits``.
