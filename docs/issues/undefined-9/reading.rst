9. .. _reading-undefined-9:

   **A value outside any container** (`undefined 9`_). No reading of
   XTCE, but tcs-xtce's own API convention: the run-time codec encodes
   such a value as a container holding only it, from bit 0, padded with
   zeros to whole octets.

   Why no option: how a value is encoded alone is tcs-xtce's API contract, not a
   reading of XTCE, which has no notion of encoding a value on its own, so no
   document can rely on it.
