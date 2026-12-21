8. .. _reading-undefined-8:

   **Overlapping entries** (`undefined 8`_). tcs-xtce writes entries in
   order, so a later one overwrites; ``--resolve-open overlap:runtime-error``
   refuses them.

   By default tcs-xtce refuses a document that relies on this point as
   unsupported (``--resolve-open overlap:reject``); the reading above is
   ``overlap:overwrite``, which ``overlap:tcsxtce-0`` and ``all:tcsxtce-0`` give
   too.
