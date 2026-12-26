7. .. _reading-contradictory-7:

   **More than one size on a string** (`contradictory 7`_). tcs-xtce
   follows the schema: a size tag wins over a terminator, and a
   ``DynamicValue`` or ``DiscreteLookupList`` gives a terminated or tagged
   string's whole allocation in bits ("the container entry list allocation
   in bits", XTCE 1.3 schema, ``VariableStringType``), within which the
   terminator or tag ends its characters; ``--resolve-open
   string-sizes:reject`` refuses either, as the Element Description calls
   them errors.

   By default tcs-xtce refuses a document that relies on this point as
   unsupported (``--resolve-open string-sizes:reject``); the reading above is
   ``string-sizes:tag-or-terminator``, which ``string-sizes:tcsxtce-0`` and
   ``all:tcsxtce-0`` give too.
