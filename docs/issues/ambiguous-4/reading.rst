4. .. _reading-ambiguous-4:

   **Array and aggregate layout** (`ambiguous 4`_). tcs-xtce packs array
   elements and aggregate members with no padding between them.

   Why no option: the XTCE 1.2 and 1.3 schemas call an aggregate's members
   contiguous and packed (XTCE 1.3 schema, ``AggregateDataType``, lines 3165 and
   3172), and no document gives a size to pad array elements by, so packing is
   the only layout that can be computed from what XTCE says.
