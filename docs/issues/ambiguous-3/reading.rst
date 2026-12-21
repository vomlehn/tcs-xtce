3. .. _reading-ambiguous-3:

   ``FixedValueEntry`` **values** (`ambiguous 3`_). tcs-xtce reads the
   value as a big-endian number and keeps its low ``sizeInBits`` bits, so
   ``A5`` in 4 bits is ``5``; a value with fewer bits than its size gets
   leading zeros, or with ``--resolve-open fixed-value-short:reject`` is
   refused.

   By default tcs-xtce refuses a document that relies on this point as
   unsupported (``--resolve-open fixed-value-short:reject``); the reading above
   is ``fixed-value-short:zero-extend``, which ``fixed-value-short:tcsxtce-0``
   and ``all:tcsxtce-0`` give too.
