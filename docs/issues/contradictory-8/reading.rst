8. .. _reading-contradictory-8:

   **What** ``SizeRangeInCharacters`` **restricts** (`contradictory 8`_).
   By default tcs-xtce rejects it, as unsupported, as it can't tell which
   of the three readings is meant. ``--resolve-open
   size-range:characters`` reads it as its name does, and as the public
   documents that use it (the BogusSAT documents, with ``minInclusive="1"
   maxInclusive="256"``) seem to: the least and most characters a value
   may have, counting Unicode code points, so that a character of
   several bytes is one. Decoding and encoding refuse a value outside it
   with ``OutOfRange``. A length in bits and a range of character codes
   aren't offered.
