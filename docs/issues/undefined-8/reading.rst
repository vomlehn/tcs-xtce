8. .. _reading-undefined-8:

   **Overlapping entries** (`undefined 8`_). tcs-xtce writes entries in
   order, so a later one overwrites; ``--resolve-open overlap:runtime-error``
   refuses them. The point doesn't cover an entry that a value places,
   through the distance of a ``containerEnd`` location or the entry's own
   size (the user's decision, 2026-12-27), which includes the size of
   copies a value counts, laid back from a ``containerEnd`` location at a
   fixed distance (the user's decision, 2026-12-31), nor one located from
   the next entry whose start a value gives, through the distance or its
   size (the user's decision, 2026-12-30): where the value puts it before
   the end of the entry before it, decoding fails with ``BadPosition``
   under every reading, never reading those bits again, and no reading
   refuses the document for it, or for the entry after it, which starts
   no earlier than it ends.

   By default tcs-xtce refuses a document that relies on this point as
   unsupported (``--resolve-open overlap:reject``); the reading above is
   ``overlap:overwrite``, which ``overlap:tcsxtce-0`` and ``all:tcsxtce-0`` give
   too.
