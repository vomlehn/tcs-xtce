7. .. _reading-ambiguous-7:

   **An array's** ``StartingIndex`` (`ambiguous 7`_). The schema says
   "Indexes are zero based" (XTCE 1.3 schema, ``DimensionType``, line
   3423), but since XTCE 1.2 an array type's own dimensions may start at
   another index, and nothing says whether the dimension then holds
   ``EndingIndex`` - ``StartingIndex`` + 1 elements, indexed from
   ``StartingIndex``, or ``EndingIndex`` + 1 with the first ones absent.
   The two agree where every dimension of the type starts at 0. Under
   ``--resolve-open starting-index:offset``, tcs-xtce 0's reading,
   tcs-xtce's own, which follows the schema's word ``StartingIndex``,
   the dimension is ``EndingIndex`` - ``StartingIndex`` + 1 long, indexed
   from ``StartingIndex``. An entry's ``DimensionList``, which gives part
   of an array, is in the type's indexes under it.

   By default tcs-xtce refuses an array type with a dimension whose
   ``StartingIndex`` isn't a ``FixedValue`` of 0 as unsupported
   (``--resolve-open starting-index:reject``), one another value gives
   among them, as that value may not be 0; the reading of tcs-xtce 0 is
   ``starting-index:offset``, which ``starting-index:tcsxtce-0`` and
   ``all:tcsxtce-0`` give too.
